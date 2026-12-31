//! The image has the project, its dependencies, git and GNU timeout, and starts in the project's folder.
//! If it has a label called test, that command runs the project's own tests. They go first, and must pass.
//! A label called memory sets the container's memory limit, which is 1g otherwise.

use serde_json::Value;
use std::{
    env,
    error::Error,
    fmt, fs,
    io::{self, Read, Write},
    path::Path,
    process::{Command, Stdio},
    thread,
};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// The last line that the program prints, unless it refuses or something fails.
#[derive(PartialEq)]
pub enum Answer {
    OwnTestsPass,
    DoesntFail,
    CouldntRun,
    FailsAsClaimed,
    FailsAsClaimedAndPassesWithFix,
    FailsAsClaimedButFailsWithFix,
    Saved,
}

/// The prompts and the docs rely on these words.
impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::OwnTestsPass => "OWN_TESTS_PASS",
            Self::DoesntFail => "DOESNT_FAIL",
            Self::CouldntRun => "COULDNT_RUN",
            Self::FailsAsClaimed => "FAILS_AS_CLAIMED",
            Self::FailsAsClaimedAndPassesWithFix => "FAILS_AS_CLAIMED_AND_PASSES_WITH_FIX",
            Self::FailsAsClaimedButFailsWithFix => "FAILS_AS_CLAIMED_BUT_FAILS_WITH_FIX",
            Self::Saved => "SAVED",
        })
    }
}

/// Only this much of the end of a test's output is kept.
const KEPT: usize = 1_000_000;

/// Docker's own code for most of its failures. `run` returns it for all of them, and never for a script's own code.
const DOCKER_FAILED: i32 = 125;

/// The reason can quote the finding, so it is kept on one line.
pub fn refused(reason: &str) -> Box<dyn Error> {
    format!("REFUSED: {}", reason.replace(char::is_control, " ")).into()
}

pub fn check_patch(patch: &Path) -> Result<()> {
    if !fs::metadata(patch).is_ok_and(|patch| patch.is_file() && patch.len() > 0) {
        return Err(refused("the patch isn't a file, or is empty"));
    }
    Ok(())
}

/// The patch adds the test, `command` runs it, and `failure` is text its output must show, but the patch must not.
/// If the test fails as claimed, it runs once more with the fix, if there is one, and must then pass.
/// If it can't run with the fix, the answer is the same as without one, unless that is because Docker failed.
pub fn reproduce(
    image: &str,
    patch: &Path,
    command: &str,
    failure: &str,
    fix: Option<&Path>,
) -> Result<Answer> {
    let failure = failure.trim_end_matches('\n').as_bytes();
    if command.is_empty() || failure.is_empty() {
        return Err(refused("the command or the failure text is empty"));
    }
    check_patch(patch)?;
    if let Some(fix) = fix {
        check_patch(fix)?;
    }
    let name = |file: &Path| file.file_name().unwrap_or_default().display().to_string();
    let test_name = name(patch);
    // A test that crashes often prints its own source, so text from the patch would match without the test running.
    let patch = fs::read(patch)?;
    if contains(&patch, failure) {
        return Err(refused("the patch contains the failure text"));
    }

    if own_tests(image)? == Some(false) {
        return Ok(Answer::CouldntRun);
    }
    let labels = labels(image)?;
    let memory = memory(&labels);

    // Git's warnings are left out.
    let script =
        r#"log=$(git apply - 2>&1) || { echo "$log"; exit 126; }; exec sh -c "$1" </dev/null 2>&1"#;
    let (code, output) = run(image, memory, patch.clone(), script, command)?;
    heading("The finding's test", &test_name, code);
    io::stdout().write_all(&output)?;
    println!("\nExit code: {code}");
    let answer = match code {
        0 => Answer::DoesntFail,
        _ if stopped(code) => Answer::CouldntRun,
        _ if contains(&output, failure) => Answer::FailsAsClaimed,
        _ => Answer::CouldntRun,
    };
    let Some(fix) = fix.filter(|_| answer == Answer::FailsAsClaimed) else {
        return Ok(answer);
    };

    // The fix comes first, or it could change the same line in a test that sits in the same file.
    let patches = [&fs::read(fix)?[..], b"\n", &patch].concat();
    let (code, output) = run(image, memory, patches, script, command)?;
    let names = format!("{} and {test_name}", name(fix));
    heading("The finding's test with the fix", &names, code);
    io::stdout().write_all(&output)?;
    println!("\nExit code: {code}");
    if code == DOCKER_FAILED {
        return Ok(Answer::CouldntRun);
    }
    if stopped(code) {
        println!("The test couldn't run with the fix, so the fix is left out.");
        return Ok(answer);
    }
    Ok(match code {
        0 => Answer::FailsAsClaimedAndPassesWithFix,
        _ => Answer::FailsAsClaimedButFailsWithFix,
    })
}

/// Whether the project's own tests pass. None if the image has no label for them.
pub fn own_tests(image: &str) -> Result<Option<bool>> {
    let labels = labels(image)?;
    let Some(own) = label(&labels, "test") else {
        return Ok(None);
    };
    let script = r#"exec sh -c "$1" </dev/null 2>&1"#;
    let (code, output) = run(image, memory(&labels), Vec::new(), script, own)?;
    println!("[swarm-review] The project's own tests");
    io::stdout().write_all(&output)?;
    if code != 0 {
        println!("The project's own tests fail, so a new failure proves nothing.");
    }
    Ok(Some(code == 0))
}

/// An empty label counts as not set.
fn label<'a>(labels: &'a Value, name: &str) -> Option<&'a str> {
    labels[name].as_str().filter(|text| !text.is_empty())
}

fn memory(labels: &Value) -> &str {
    label(labels, "memory").unwrap_or("1g")
}

/// Printed outside the container's output, so it can't count as the failure text.
/// After these codes we don't know whether the patches were applied, so it doesn't say so.
fn heading(part: &str, patches: &str, code: i32) {
    if matches!(code, DOCKER_FAILED | 126 | 137 | 143) {
        println!("\n[swarm-review] {part}");
    } else {
        println!("\n[swarm-review] {part}, {patches} applied");
    }
}

/// 126: the patch didn't apply. 126 and 127: no such command.
/// 137: killed, by the time limit or for memory. 143: stopped from outside.
pub fn stopped(code: i32) -> bool {
    matches!(code, DOCKER_FAILED | 126 | 127 | 137 | 143)
}

pub fn contains(text: &[u8], part: &[u8]) -> bool {
    text.windows(part.len()).any(|window| window == part)
}

fn labels(image: &str) -> Result<Value> {
    let output = Command::new("docker")
        .args([
            "image",
            "inspect",
            "--format",
            "{{json .Config.Labels}}",
            image,
        ])
        .output()
        .map_err(|error| format!("docker: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }
    Ok(serde_json::from_slice(&output.stdout)?)
}

/// Run a shell script in a new container, with the patches as its input and `command` as `$1`.
/// timeout is the container's first process, so the test can't freeze it, and everything stops when it ends.
/// That is why there is no --init.
/// `docker run` ends with 1 if Docker is off, and with 125 if it fails in another way.
/// So in the container, a script's own 1 becomes 99, and its own 125 becomes 126.
pub fn run(
    image: &str,
    memory: &str,
    patches: Vec<u8>,
    script: &str,
    command: &str,
) -> Result<(i32, Vec<u8>)> {
    let limit = env::var("TIMEOUT").unwrap_or_default();
    let limit = if limit.is_empty() { "300" } else { &limit };
    let outer = r#"sh -c "$1" sh "$2"; code=$?; case $code in 1) exit 99 ;; 125) exit 126 ;; esac; exit $code"#;
    let (mut reader, writer) = io::pipe()?;
    // The command is dropped here, and its ends of the pipe with it, or the reading below would never end.
    let docker = Command::new("docker")
        .args([
            "run",
            "--rm",
            "-i",
            "--pull",
            "never",
            "--network",
            "none",
            "--log-driver",
            "none",
        ])
        .args([
            "--cap-drop",
            "ALL",
            "--security-opt",
            "no-new-privileges",
            "--pids-limit",
            "1024",
        ])
        .args(["--memory", memory, "--entrypoint", "timeout", image])
        .args(["-s", "KILL", limit])
        .args(["sh", "-c", outer, "sh", script, command])
        .stdin(Stdio::piped())
        .stdout(writer.try_clone()?)
        .stderr(writer)
        .spawn();
    let mut docker = match docker {
        Ok(docker) => docker,
        Err(error) => return Ok((DOCKER_FAILED, format!("docker: {error}").into())),
    };
    // On its own thread, because a long patch fills the pipe. It fails if the container ends early, which is fine.
    let mut input = docker.stdin.take().unwrap();
    thread::spawn(move || input.write_all(&patches));

    let mut output = Vec::new();
    let mut chunk = [0; 65536];
    loop {
        let read = reader.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        output.extend_from_slice(&chunk[..read]);
        if output.len() > 2 * KEPT {
            output.drain(..output.len() - KEPT);
        }
    }
    output.drain(..output.len().saturating_sub(KEPT));
    let code = match docker.wait()?.code() {
        // Without a code, the docker command itself was killed.
        Some(1) | None => DOCKER_FAILED,
        Some(99) => 1,
        Some(code) => code,
    };
    Ok((code, output))
}

//! The image has the project, its dependencies, git and GNU timeout, and starts in the project's folder.
//! If it has a label called test, that command runs the project's own tests. They go first, and must pass.
//! A label called memory sets the container's memory limit, which is 1g otherwise.

use serde_json::Value;
use std::{
    env,
    error::Error,
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    process::Command,
};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Only this much of the end of a test's output is kept.
const KEPT: usize = 1_000_000;

/// The reason can quote the finding, so it is kept on one line.
pub fn refused(reason: &str) -> Box<dyn Error> {
    format!("refused: {}", reason.replace(char::is_control, " ")).into()
}

pub fn check_patch(patch: &Path) -> Result<()> {
    if !fs::metadata(patch).is_ok_and(|patch| patch.is_file() && patch.len() > 0) {
        return Err(refused("the patch isn't a file, or is empty"));
    }
    Ok(())
}

/// The patch adds the test, `command` runs it, and `failure` is text its output must show, but the patch must not.
pub fn reproduce(image: &str, patch: &Path, command: &str, failure: &str) -> Result<&'static str> {
    let failure = failure.trim_end_matches('\n').as_bytes();
    if command.is_empty() || failure.is_empty() {
        return Err(refused("the command or the failure text is empty"));
    }
    check_patch(patch)?;
    // A test that crashes often prints its own source, so text from the patch would match without the test running.
    if contains(&fs::read(patch)?, failure) {
        return Err(refused("the patch contains the failure text"));
    }

    let labels = labels(image)?;
    // An empty label counts as not set.
    let label = |name: &str| labels[name].as_str().filter(|text| !text.is_empty());
    let memory = label("memory").unwrap_or("1g");
    if let Some(own) = label("test") {
        let (code, output) = run(
            image,
            memory,
            patch,
            r#"exec sh -c "$1" </dev/null 2>&1"#,
            own,
        )?;
        if code != 0 {
            io::stdout().write_all(&output)?;
            println!("The project's own tests fail, so a new failure proves nothing.");
            return Ok("couldn't run");
        }
    }

    // Git's warnings are left out.
    let script =
        r#"log=$(git apply - 2>&1) || { echo "$log"; exit 125; }; exec sh -c "$1" </dev/null 2>&1"#;
    let (code, output) = run(image, memory, patch, script, command)?;
    io::stdout().write_all(&output)?;
    println!("\nExit code: {code}");
    Ok(match code {
        0 => "doesn't fail",
        // 125: the patch didn't apply, or Docker failed. 126 and 127: no such command.
        // 137: killed, by the time limit or for memory. 143: stopped from outside.
        125 | 126 | 127 | 137 | 143 => "couldn't run",
        _ if contains(&output, failure) => "fails as claimed",
        _ => "couldn't run",
    })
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

/// Run a shell script in a new container, with the patch as its input and `command` as `$1`.
/// timeout is the container's first process, so the test can't freeze it, and everything stops when it ends.
/// That is why there is no --init.
fn run(
    image: &str,
    memory: &str,
    patch: &Path,
    script: &str,
    command: &str,
) -> Result<(i32, Vec<u8>)> {
    let limit = env::var("TIMEOUT").unwrap_or_default();
    let limit = if limit.is_empty() { "300" } else { &limit };
    let (mut reader, writer) = io::pipe()?;
    // The command is dropped here, and its ends of the pipe with it, or the reading below would never end.
    let mut docker = Command::new("docker")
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
        .args(["-s", "KILL", limit, "sh", "-c", script, "sh", command])
        .stdin(File::open(patch)?)
        .stdout(writer.try_clone()?)
        .stderr(writer)
        .spawn()?;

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
    // Docker itself was killed if there is no code.
    Ok((docker.wait()?.code().unwrap_or(137), output))
}

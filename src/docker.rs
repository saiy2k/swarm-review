//! Everything that starts Docker.
//! The image has the project, its dependencies, git and GNU timeout, and starts in the project's folder.

use crate::answer::Result;
use serde_json::Value;
use std::{
    env,
    io::{self, Read, Write},
    process::{Command, Stdio},
    thread,
};

/// Only this much of the end of a test's output is kept.
const KEPT: usize = 1_000_000;

/// Docker's own code for most of its failures. `run` returns it for all of them, and never for a script's own code.
pub const DOCKER_FAILED: i32 = 125;

/// Says that git itself failed. Its own codes don't, because `docker run` also ends with 1 if Docker is off.
const GIT_FAILED: i32 = 99;

/// Stands for a script's own 1, because `docker run` also ends with 1 if Docker is off.
const SCRIPT_ENDED_WITH_1: i32 = 99;

/// The shell's code for a command that it can't execute. Ours too, for a patch that doesn't apply.
pub const CANNOT_RUN: i32 = 126;

/// The shell's code for a command that doesn't exist.
pub const COMMAND_NOT_FOUND: i32 = 127;

/// Killed, by the time limit or for memory.
pub const KILLED: i32 = 137;

/// Stopped from outside.
pub const TERMINATED: i32 = 143;

/// Whether the test couldn't start, or didn't get to its end.
pub fn stopped(code: i32) -> bool {
    matches!(
        code,
        DOCKER_FAILED | CANNOT_RUN | COMMAND_NOT_FOUND | KILLED | TERMINATED
    )
}

/// An empty label counts as not set.
pub struct Labels(Value);

impl Labels {
    pub fn read(image: &str) -> Result<Self> {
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
        Ok(Self(serde_json::from_slice(&output.stdout)?))
    }

    /// The command that runs the project's own tests.
    pub fn test(&self) -> Option<&str> {
        self.get("test")
    }

    /// The container's memory limit.
    pub fn memory(&self) -> &str {
        self.get("memory").unwrap_or("1g")
    }

    fn get(&self, name: &str) -> Option<&str> {
        self.0[name].as_str().filter(|text| !text.is_empty())
    }
}

/// A new container that takes input, has no internet and no log, and is deleted when it ends.
/// The image must be on this computer.
fn container() -> Command {
    let mut docker = Command::new("docker");
    docker.args(["run", "--rm", "-i", "--pull", "never", "--network", "none"]);
    docker.args(["--log-driver", "none"]);
    docker
}

/// None if Docker failed, which says nothing about the finding. An error is git's own.
pub fn git_in_image(image: &str, args: &[&str], input: Stdio) -> Result<Option<Vec<u8>>> {
    let output = match container()
        .args(["--entrypoint", "sh", image, "-c"])
        .arg(format!(r#"git "$@" || exit {GIT_FAILED}"#))
        .arg("git")
        .args(args)
        .stdin(input)
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            eprintln!("docker: {error}");
            return Ok(None);
        }
    };
    let error = String::from_utf8_lossy(&output.stderr);
    match output.status.code() {
        Some(0) => Ok(Some(output.stdout)),
        Some(GIT_FAILED) => Err(error.into()),
        _ => {
            eprintln!("{}", error.trim_end());
            Ok(None)
        }
    }
}

/// Run a shell script in a new container, with the patch as its input and `command` as `$1`.
/// timeout is the container's first process, so the test can't freeze it, and everything stops when it ends.
/// That is why there is no --init.
/// `docker run` ends with 1 if Docker is off, and with `DOCKER_FAILED` if it fails in another way. So in the container,
/// a script's own 1 becomes `SCRIPT_ENDED_WITH_1`, and its own `DOCKER_FAILED` becomes `CANNOT_RUN`.
pub fn run(
    image: &str,
    memory: &str,
    patch: Vec<u8>,
    script: &str,
    command: &str,
) -> Result<(i32, Vec<u8>)> {
    let limit = env::var("TIMEOUT").unwrap_or_default();
    let limit = if limit.is_empty() { "300" } else { &limit };
    let outer = format!(
        r#"sh -c "$1" sh "$2"; code=$?; case $code in 1) exit {SCRIPT_ENDED_WITH_1} ;; {DOCKER_FAILED}) exit {CANNOT_RUN} ;; esac; exit $code"#
    );
    let (reader, writer) = io::pipe()?;
    // The command is dropped here, and its ends of the pipe with it, or the reading below would never end.
    let docker = container()
        .args(["--cap-drop", "ALL"])
        .args(["--security-opt", "no-new-privileges"])
        .args(["--pids-limit", "1024", "--memory", memory])
        .args(["--entrypoint", "timeout", image, "-s", "KILL", limit])
        .args(["sh", "-c", &outer, "sh", script, command])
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
    thread::spawn(move || input.write_all(&patch));

    let output = read_end(reader)?;
    Ok((script_code(docker.wait()?.code()), output))
}

/// Read everything, and return the last `KEPT` bytes.
fn read_end(mut reader: impl Read) -> io::Result<Vec<u8>> {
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
    Ok(output)
}

/// What `run` returns when `docker run` ends with this code.
fn script_code(code: Option<i32>) -> i32 {
    match code {
        // Without a code, the docker command itself was killed.
        Some(1) | None => DOCKER_FAILED,
        Some(SCRIPT_ENDED_WITH_1) => 1,
        Some(code) => code,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn codes() {
        for (docker, script) in [
            (Some(0), 0),
            (Some(SCRIPT_ENDED_WITH_1), 1),
            (Some(2), 2),
            (Some(1), DOCKER_FAILED),
            (Some(DOCKER_FAILED), DOCKER_FAILED),
            (None, DOCKER_FAILED),
        ] {
            assert_eq!(script_code(docker), script, "{docker:?}");
        }
        let codes = [
            DOCKER_FAILED,
            CANNOT_RUN,
            COMMAND_NOT_FOUND,
            KILLED,
            TERMINATED,
        ];
        assert!(codes.into_iter().all(stopped));
        assert!(
            ![0, 1, 2, SCRIPT_ENDED_WITH_1, 101, 139]
                .into_iter()
                .any(stopped)
        );
    }

    #[test]
    fn labels() {
        let set = Labels(json!({"test": "cargo test", "memory": "4g"}));
        assert_eq!((set.test(), set.memory()), (Some("cargo test"), "4g"));
        // Docker prints null for an image without labels.
        for not_set in [json!({"test": "", "memory": ""}), json!({}), json!(null)] {
            let labels = Labels(not_set);
            assert_eq!((labels.test(), labels.memory()), (None, "1g"));
        }
    }

    #[test]
    fn only_the_end_of_a_long_output_is_kept() {
        assert_eq!(read_end(&b"short"[..]).unwrap(), b"short");
        for length in [KEPT, 2 * KEPT, 3 * KEPT] {
            let long = io::repeat(b'x').take(length as u64).chain(&b"end"[..]);
            let output = read_end(long).unwrap();
            assert_eq!(output.len(), KEPT);
            assert!(output.ends_with(b"xend"));
        }
    }
}

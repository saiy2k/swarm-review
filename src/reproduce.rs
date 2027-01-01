//! Runs a finding's test, to see if it fails as claimed. The project's own tests go first, and must pass.

use crate::{
    answer::{Answer, Result, refused},
    docker::{CANNOT_RUN, DOCKER_FAILED, KILLED, Labels, TERMINATED, run, stopped},
    finding::non_empty_file,
    own_tests::own_tests,
};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

/// The patch adds the test, `command` runs it, and `failure` is text its output must show, but the patch must not.
pub fn reproduce(image: &str, patch: &Path, command: &str, failure: &str) -> Result<Answer> {
    let failure = failure.trim_end_matches('\n').as_bytes();
    if command.is_empty() || failure.is_empty() {
        return Err(refused("the command or the failure text is empty"));
    }
    non_empty_file(patch)?;
    let name = patch.file_name().unwrap_or_default().display().to_string();
    // A test that crashes often prints its own source, so text from the patch would match without the test running.
    let patch = fs::read(patch)?;
    if contains(&patch, failure) {
        return Err(refused("the patch contains the failure text"));
    }

    if own_tests(image)? == Some(false) {
        return Ok(Answer::CouldntRun);
    }
    let labels = Labels::read(image)?;
    // Git's warnings are left out.
    let script = format!(
        r#"log=$(git apply - 2>&1) || {{ echo "$log"; exit {CANNOT_RUN}; }}; exec sh -c "$1" </dev/null 2>&1"#
    );
    let (code, output) = run(image, labels.memory(), patch, &script, command)?;
    println!("{}", heading(&name, code));
    io::stdout().write_all(&output)?;
    println!("\nExit code: {code}");

    Ok(match code {
        0 => Answer::DoesntFail,
        _ if stopped(code) => Answer::CouldntRun,
        _ if contains(&output, failure) => Answer::FailsAsClaimed,
        _ => Answer::CouldntRun,
    })
}

/// Printed outside the container's output, so it can't count as the failure text.
/// After these codes we don't know whether the patch was applied, so it doesn't say so.
fn heading(patch: &str, code: i32) -> String {
    if matches!(code, DOCKER_FAILED | CANNOT_RUN | KILLED | TERMINATED) {
        "\n[swarm-review] The finding's test".into()
    } else {
        format!("\n[swarm-review] The finding's test, {patch} applied")
    }
}

pub fn contains(text: &[u8], part: &[u8]) -> bool {
    text.windows(part.len()).any(|window| window == part)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::docker::COMMAND_NOT_FOUND;
    use std::{env, process};

    /// All of this is refused before Docker starts.
    #[test]
    fn what_is_refused() {
        let folder = env::temp_dir().join(format!("swarm-review-reproduce-{}", process::id()));
        fs::create_dir(&folder).unwrap();
        let [good, empty] = ["good.patch", "empty.patch"].map(|name| folder.join(name));
        fs::write(&good, "+assert add(1) == 4\n").unwrap();
        fs::write(&empty, "").unwrap();
        let no_text = "the command or the failure text is empty";
        let no_patch = format!("{} isn't a file, or is empty", empty.display());
        let cases = [
            (&good, "", "3 == 4", no_text),
            (&good, "pytest", "", no_text),
            (&good, "pytest", "\n", no_text),
            (&empty, "pytest", "3 == 4", &no_patch),
            (
                &good,
                "pytest",
                "add(1) == 4",
                "the patch contains the failure text",
            ),
        ]
        .map(|(patch, command, failure, reason)| {
            (reproduce("no-such-image", patch, command, failure), reason)
        });
        fs::remove_dir_all(&folder).unwrap();
        for (answer, reason) in cases {
            let error = answer.err().unwrap().to_string();
            assert_eq!(error, format!("REFUSED: {reason}"));
        }
    }

    #[test]
    fn text_in_the_output() {
        assert!(contains(b"E  assert 3 == 4\n", b"assert 3 == 4"));
        assert!(contains(b"\xff\nend", b"\nend"));
        assert!(!contains(b"assert 3 ==", b"assert 3 == 4"));
        assert!(!contains(b"", b"x"));
    }

    #[test]
    fn heading_says_applied_only_if_we_know() {
        let applied = "\n[swarm-review] The finding's test, a.patch applied";
        for code in [0, 1, COMMAND_NOT_FOUND] {
            assert_eq!(heading("a.patch", code), applied);
        }
        for code in [DOCKER_FAILED, CANNOT_RUN, KILLED, TERMINATED] {
            assert_eq!(
                heading("a.patch", code),
                "\n[swarm-review] The finding's test"
            );
        }
    }
}

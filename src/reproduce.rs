//! Runs a finding's test, to see if it fails as claimed. The project's own tests go first, and must pass.

use crate::{
    answer::{Answer, Result, refused},
    docker::{DOCKER_FAILED, Labels, run, stopped},
    own_tests::own_tests,
    patch::non_empty_file,
};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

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
    non_empty_file(patch)?;
    if let Some(fix) = fix {
        non_empty_file(fix)?;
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
    let labels = Labels::read(image)?;
    let run_test = |part: &str, names: &str, patches: Vec<u8>| -> Result<(i32, Vec<u8>)> {
        // Git's warnings are left out.
        let script = r#"log=$(git apply - 2>&1) || { echo "$log"; exit 126; }; exec sh -c "$1" </dev/null 2>&1"#;
        let (code, output) = run(image, labels.memory(), patches, script, command)?;
        println!("{}", heading(part, names, code));
        io::stdout().write_all(&output)?;
        println!("\nExit code: {code}");
        Ok((code, output))
    };

    let (code, output) = run_test("The finding's test", &test_name, patch.clone())?;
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
    let names = format!("{} and {test_name}", name(fix));
    let (code, _) = run_test("The finding's test with the fix", &names, patches)?;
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

/// Printed outside the container's output, so it can't count as the failure text.
/// After these codes we don't know whether the patches were applied, so it doesn't say so.
fn heading(part: &str, patches: &str, code: i32) -> String {
    if matches!(code, DOCKER_FAILED | 126 | 137 | 143) {
        format!("\n[swarm-review] {part}")
    } else {
        format!("\n[swarm-review] {part}, {patches} applied")
    }
}

pub fn contains(text: &[u8], part: &[u8]) -> bool {
    text.windows(part.len()).any(|window| window == part)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_in_the_output() {
        assert!(contains(b"E  assert 3 == 4\n", b"assert 3 == 4"));
        assert!(contains(b"\xff\nend", b"\nend"));
        assert!(!contains(b"assert 3 ==", b"assert 3 == 4"));
        assert!(!contains(b"", b"x"));
    }

    #[test]
    fn heading_says_applied_only_if_we_know() {
        let applied = "\n[swarm-review] The test, a.patch applied";
        for code in [0, 1, 127] {
            assert_eq!(heading("The test", "a.patch", code), applied);
        }
        for code in [125, 126, 137, 143] {
            assert_eq!(
                heading("The test", "a.patch", code),
                "\n[swarm-review] The test"
            );
        }
    }
}

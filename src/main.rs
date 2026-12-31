mod answer;
mod check;
mod docker;
mod finding;
mod own_tests;
mod patch;
mod pictures;
mod report;
mod reproduce;

use std::{env, path::Path, process::ExitCode};

const USAGE: &str = "\
USAGE
    swarm-review check IMAGE [FINDING]
    swarm-review reproduce IMAGE PATCH COMMAND FAILURE [FIX]
    swarm-review fetch OWNER/NAME ISSUE FOLDER

    The arguments must be UTF-8. The last line is the answer: one of those
    below, or \"REFUSED: \" and the reason.

COMMANDS
    check
        Run the project's own tests in a container with no internet.
        With a finding, first check that it has the right format, and then
        also reproduce it. Deletes the fix if the test can't run with it,
        unless Docker failed.

        Answers without a finding:
            OWN_TESTS_PASS
            COULDNT_RUN

        Answers with a finding:
            The same as for reproduce.

    reproduce
        Run one finding's test in a container with no internet, and say
        whether it fails as claimed. If it does, run it once more with the
        patch FIX, if there is one, and say whether it passes.

        Answers:
            DOESNT_FAIL
            COULDNT_RUN
            FAILS_AS_CLAIMED

        With a fix, also:
            FAILS_AS_CLAIMED_AND_PASSES_WITH_FIX
            FAILS_AS_CLAIMED_BUT_FAILS_WITH_FIX

    fetch
        Save a user's report on GitHub as report.md in a new folder, with
        its pictures next to it. Needs gh, signed in, and curl.

        Answers:
            SAVED

ENVIRONMENT
    TIMEOUT
        The limit for a test in seconds, 300 unless set. 0 means no limit.";

fn main() -> ExitCode {
    let args = env::args_os().skip(1).map(|arg| arg.into_string().ok());
    let args: Vec<String> = args.collect::<Option<_>>().unwrap_or_default();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let answer = match args[..] {
        ["check", image] => check::check_image(image),
        ["check", image, finding] => check::check(image, Path::new(finding)),
        ["reproduce", image, patch, command, failure, ref fix @ ..] if fix.len() <= 1 => {
            let fix = fix.first().map(Path::new);
            reproduce::reproduce(image, Path::new(patch), command, failure, fix)
        }
        ["fetch", repository, issue, folder] => report::fetch(repository, issue, Path::new(folder)),
        _ => Err(USAGE.into()),
    };
    match answer {
        Ok(answer) => {
            println!("{answer}");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("{}", reason.to_string().trim_end());
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::USAGE;
    use crate::answer::Answer::{self, *};

    #[test]
    fn usage_lists_every_answer() {
        let mut next = Some(OwnTestsPass);
        while let Some(answer) = next {
            let word = answer.to_string();
            // The whole line, because one answer can be the start of another.
            assert!(USAGE.lines().any(|line| line.trim() == word), "{word}");
            next = after(answer);
        }
    }

    /// Without a catch-all, so that this doesn't compile until a new answer is added here too.
    fn after(answer: Answer) -> Option<Answer> {
        match answer {
            OwnTestsPass => Some(DoesntFail),
            DoesntFail => Some(CouldntRun),
            CouldntRun => Some(FailsAsClaimed),
            FailsAsClaimed => Some(FailsAsClaimedAndPassesWithFix),
            FailsAsClaimedAndPassesWithFix => Some(FailsAsClaimedButFailsWithFix),
            FailsAsClaimedButFailsWithFix => Some(Saved),
            Saved => None,
        }
    }
}

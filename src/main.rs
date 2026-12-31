mod check;
mod report;
mod reproduce;

use std::{env, path::Path, process::ExitCode};

const USAGE: &str = "\
swarm-review check IMAGE [FINDING]
    Run the project's own tests in a container with no internet. With a finding, first check that it has the right format, and then also reproduce it. Deletes the fix if the test can't run with it, unless Docker failed.
swarm-review reproduce IMAGE PATCH COMMAND FAILURE [FIX]
    Run one finding's test in a container with no internet, and say whether it fails as claimed.
    If it does, run it once more with the patch FIX, and say whether it passes.
swarm-review fetch OWNER/NAME ISSUE FOLDER
    Save a user's report on GitHub as report.md in a new folder, with its pictures next to it. Needs gh, signed in, and curl.

The arguments must be UTF-8. The last line is the answer: OWN_TESTS_PASS, DOESNT_FAIL, COULDNT_RUN, SAVED, FAILS_AS_CLAIMED, or with a fix, FAILS_AS_CLAIMED_AND_PASSES_WITH_FIX or FAILS_AS_CLAIMED_BUT_FAILS_WITH_FIX. Or it is \"REFUSED: \" and the reason.
TIMEOUT is the limit for a test in seconds, 300 unless set. 0 means no limit.";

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

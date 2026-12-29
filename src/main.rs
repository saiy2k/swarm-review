mod check;
mod report;
mod reproduce;

use std::{env, path::Path, process::ExitCode};

const USAGE: &str = "\
swarm-review check IMAGE FINDING
    Check that a finding has the right format, then reproduce it.
swarm-review reproduce IMAGE PATCH COMMAND FAILURE [FIX]
    Run one finding's test in a container with no internet, and say whether it fails as claimed.
    If it does, run it once more with the patch FIX, and say whether it passes.
swarm-review fetch OWNER/NAME ISSUE FOLDER
    Save a user's report on GitHub as report.md in a new folder, with its pictures next to it. Needs gh, signed in, and curl.

The arguments must be UTF-8. The last line is the answer: FAILS_AS_CLAIMED, which can go on to say whether it passes with the fix, DOESNT_FAIL, COULDNT_RUN, SAVED, or \"REFUSED: \" and the reason.
TIMEOUT is the limit for a test in seconds, 300 unless set. 0 means no limit.";

fn main() -> ExitCode {
    let args = env::args_os().skip(1).map(|arg| arg.into_string().ok());
    let args: Vec<String> = args.collect::<Option<_>>().unwrap_or_default();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let answer = match args[..] {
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

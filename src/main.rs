mod check;
mod reproduce;

use std::{env, path::Path, process::ExitCode};

const USAGE: &str = "\
swarm-review check IMAGE FINDING
    Check that a finding has the right form, then reproduce it.
swarm-review reproduce IMAGE PATCH COMMAND FAILURE
    Run one finding's test in a container with no internet, and say whether it fails as claimed.

The last line is the answer: \"fails as claimed\", \"doesn't fail\", \"couldn't run\", or \"refused: \" and the reason.
TIMEOUT is the limit in seconds, 300 unless set. 0 means no limit.";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let answer = match args[..] {
        ["check", image, finding] => check::check(image, Path::new(finding)),
        ["reproduce", image, patch, command, failure] => {
            reproduce::reproduce(image, Path::new(patch), command, failure)
        }
        _ => Err(USAGE.into()),
    };
    match answer {
        Ok(answer) => {
            println!("{answer}");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("{reason}");
            ExitCode::from(2)
        }
    }
}

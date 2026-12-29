mod check;
mod reproduce;

use std::{env, path::Path, process::ExitCode};

const USAGE: &str = "\
swarm-review check IMAGE FINDING
    Check that a finding has the right format, then reproduce it.
swarm-review reproduce IMAGE PATCH COMMAND FAILURE [FIX]
    Run one finding's test in a container with no internet, and say whether it fails as claimed.
    If it does, run it once more with the patch FIX, and say whether it passes.

The arguments must be UTF-8. The last line is the answer: \"fails as claimed\", which can go on to say whether it passes with the fix, \"doesn't fail\", \"couldn't run\", or \"refused: \" and the reason.
TIMEOUT is the limit in seconds, 300 unless set. 0 means no limit.";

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

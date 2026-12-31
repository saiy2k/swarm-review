//! Checks an image, or a finding: first its format, then whether it is about the code in the image, and then its test.

use crate::{
    answer::{Answer, Result, refused},
    docker::git_in_image,
    finding::Finding,
    own_tests::own_tests,
    patch::check_fix,
    reproduce::{contains, reproduce},
};
use std::{fs, path::Path, process::Stdio};

/// Without a finding, only the project's own tests run.
pub fn check_image(image: &str) -> Result<Answer> {
    match own_tests(image)? {
        Some(true) => Ok(Answer::OwnTestsPass),
        Some(false) => Ok(Answer::CouldntRun),
        None => Err(refused(
            "the image has no label for the project's own tests",
        )),
    }
}

pub fn check(image: &str, folder: &Path) -> Result<Answer> {
    let finding = Finding::read(folder)?;
    if !check_code(image, &finding)? {
        return Ok(Answer::CouldntRun);
    }
    let fix = finding.fix.as_deref();
    if let Some(fix) = fix
        && !check_fix(image, fix, &finding.test, &finding.file, finding.upstream)?
    {
        return Ok(Answer::CouldntRun);
    }

    let answer = reproduce(
        image,
        &finding.test,
        &finding.command,
        &finding.failure,
        fix,
    )?;
    if let Some(fix) = fix.filter(|_| answer == Answer::FailsAsClaimed) {
        // The test couldn't run with it, so it checked nothing.
        fs::remove_file(fix)?;
    }
    Ok(answer)
}

/// The image must have the finding's commit. The line the finding points to must contain the code it quotes.
/// False if Docker failed.
fn check_code(image: &str, finding: &Finding) -> Result<bool> {
    let Finding {
        commit,
        file,
        line,
        code,
        ..
    } = finding;
    let Some(head) = git_in_image(image, &["rev-parse", "HEAD"], Stdio::null())? else {
        return Ok(false);
    };
    if head.trim_ascii_end() != commit.as_bytes() {
        return Err(refused("commit isn't the one in the image"));
    }
    let blob = format!("HEAD:{file}");
    let Some(source) = git_in_image(image, &["cat-file", "blob", &blob], Stdio::null())
        .map_err(|_| refused(&format!("there is no file {file}")))?
    else {
        return Ok(false);
    };
    if !source
        .split(|byte| *byte == b'\n')
        .nth(line - 1)
        .is_some_and(|text| contains(text, code.as_bytes()))
    {
        return Err(refused(&format!(
            "line {line} of {file} doesn't say: {code}"
        )));
    }
    Ok(true)
}

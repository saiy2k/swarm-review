//! Checks an image, or a finding: first its format, then whether it is about the code in the image, and then its test.

use crate::{
    answer::{Answer, Result, refused},
    docker::{Labels, git_in_image},
    finding::Finding,
    own_tests::own_tests,
    reproduce::{contains, reproduce},
};
use std::{error::Error, fs::File, path::Path, process::Stdio};

/// Without a finding, only the project's own tests run.
pub fn check_image(image: &str) -> Result<Answer> {
    match own_tests(image)? {
        Some(true) => Ok(Answer::OwnTestsPass),
        Some(false) => Ok(Answer::CouldntRun),
        None => Err(no_own_tests()),
    }
}

fn no_own_tests() -> Box<dyn Error> {
    refused("the image has no label for the project's own tests")
}

pub fn check(image: &str, folder: &Path) -> Result<Answer> {
    let finding = Finding::read(folder)?;
    if !check_code(image, &finding)? || !check_test(image, &finding.test)? {
        return Ok(Answer::CouldntRun);
    }
    if Labels::read(image)?.test().is_none() {
        return Err(no_own_tests());
    }
    reproduce(image, &finding.test, &finding.command, &finding.failure)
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

/// The patch with the test must fit the code. It is applied in a container of its own, because with `--check`,
/// git accepts a new file beneath an existing file. False if Docker failed.
fn check_test(image: &str, test: &Path) -> Result<bool> {
    let fits = git_in_image(image, &["apply", "-"], File::open(test)?.into()).map_err(|error| {
        eprintln!("{}", error.to_string().trim_end());
        refused("test.patch isn't a patch for this code")
    })?;
    Ok(fits.is_some())
}

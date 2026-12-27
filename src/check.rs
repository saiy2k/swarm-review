//! A finding is a folder with test.patch, which adds the test, and finding.json:
//!
//! - `commit`: the full hash of the commit it is about, which the image must have checked out
//! - `file`: where the bug is, from the project's top folder
//! - `line`: the line number in that file
//! - `code`: text from that line, to show that the number is right
//! - `problem`: what goes wrong, for a person to read
//! - `command`: runs the test
//! - `failure`: text that the test prints when it fails because of the bug

use crate::reproduce::{Result, check_patch, contains, refused, reproduce};
use serde_json::{Map, Value};
use std::{fs, path::Path, process::Command};

pub fn check(image: &str, finding: &Path) -> Result<&'static str> {
    let json = fs::read(finding.join("finding.json")).unwrap_or_default();
    // Windows programs can start a file with a byte order mark.
    let json = json.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&json);
    let json: Map<String, Value> = serde_json::from_slice(json)
        .map_err(|_| refused("finding.json is missing, or isn't one JSON object"))?;
    let commit = text(&json, "commit")?;
    let file = text(&json, "file")?;
    let code = text(&json, "code")?;
    text(&json, "problem")?;
    let command = text(&json, "command")?;
    let failure = text(&json, "failure")?;
    let line = json
        .get("line")
        .and_then(Value::as_f64)
        .filter(|line| *line >= 1.0 && line.fract() == 0.0 && *line < 1e9)
        .ok_or_else(|| refused("line is missing, or isn't a line number"))? as usize;
    let patch = finding.join("test.patch");
    check_patch(&patch)?;

    if git(image, &["rev-parse", "HEAD"])?.trim_ascii_end() != commit.as_bytes() {
        return Err(refused("commit isn't the one in the image"));
    }
    let source = git(image, &["cat-file", "blob", &format!("HEAD:{file}")])
        .map_err(|_| refused(&format!("there is no file {file}")))?;
    if !source
        .split(|byte| *byte == b'\n')
        .nth(line - 1)
        .is_some_and(|text| contains(text, code.as_bytes()))
    {
        return Err(refused(&format!(
            "line {line} of {file} doesn't say: {code}"
        )));
    }

    reproduce(image, &patch, command, failure)
}

fn text<'a>(json: &'a Map<String, Value>, field: &str) -> Result<&'a str> {
    json.get(field)
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty() && !text.contains('\0'))
        .map(|text| text.trim_end_matches('\n'))
        .ok_or_else(|| refused(&format!("{field} is missing, or isn't text")))
}

fn git(image: &str, args: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new("docker")
        .args([
            "run",
            "--rm",
            "--pull",
            "never",
            "--network",
            "none",
            "--entrypoint",
            "git",
            image,
        ])
        .args(args)
        .output()
        .map_err(|error| format!("docker: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }
    Ok(output.stdout)
}

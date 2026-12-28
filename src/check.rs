//! A finding is a folder with test.patch, which adds the test, and finding.json:
//!
//! - `commit`: the full hash of the commit it is about, which the image must have checked out
//! - `file`: where the bug is, from the project's top folder
//! - `line`: the line number in that file
//! - `code`: text from that line, to show that the number is right
//! - `problem`: what goes wrong, for a person to read
//! - `command`: runs the test
//! - `failure`: text that the test prints when it fails because of the bug
//!
//! It can also have fix.patch, which adds at most three lines and removes at most three so that the test passes, and in finding.json:
//!
//! - `upstream`: the other repository, if the cause is there. `file` and `line` then point to where the project calls it
//! - `reports`: the numbers of the users' reports with this cause. `environment` and `security` are then needed too
//! - `environment`: the device, system and version
//! - `security`: whether it is a security problem. If it is, `severity` is needed too
//! - `severity`: low, medium, high or critical

use crate::reproduce::{Result, check_patch, contains, refused, reproduce, run};
use serde_json::{Map, Value};
use std::{
    fs::{self, File},
    path::Path,
    process::{Command, Stdio},
};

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
    let upstream = json.contains_key("upstream");
    if upstream {
        text(&json, "upstream")?;
    }
    check_report(&json)?;
    let patch = finding.join("test.patch");
    check_patch(&patch)?;
    let fix = finding.join("fix.patch");
    let fix = fix.exists().then_some(fix.as_path());
    if let Some(fix) = fix {
        check_patch(fix)?;
    }

    if git(image, &["rev-parse", "HEAD"], Stdio::null())?.trim_ascii_end() != commit.as_bytes() {
        return Err(refused("commit isn't the one in the image"));
    }
    let blob = format!("HEAD:{file}");
    let source = git(image, &["cat-file", "blob", &blob], Stdio::null())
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

    if let Some(fix) = fix {
        check_fix(image, fix, &patch, file, upstream)?;
    }

    reproduce(image, &patch, command, failure, fix)
}

/// The fields that say which reports a finding explains, and whether it must stay private.
fn check_report(json: &Map<String, Value>) -> Result<()> {
    let reports = json.get("reports");
    if let Some(reports) = reports {
        let number = |report: &Value| report.as_u64().is_some_and(|number| number > 0);
        if !reports
            .as_array()
            .is_some_and(|list| !list.is_empty() && list.iter().all(number))
        {
            return Err(refused("reports isn't a list of issue numbers"));
        }
        text(json, "environment")?;
    }
    let security = match json.get("security") {
        Some(Value::Bool(security)) => *security,
        None if reports.is_none() => false,
        _ => return Err(refused("security is missing, or isn't true or false")),
    };
    if reports.is_some() && !security && json.contains_key("severity") {
        return Err(refused("severity is only for a security problem"));
    }
    if (security || json.contains_key("severity"))
        && !["low", "medium", "high", "critical"].contains(&text(json, "severity")?)
    {
        return Err(refused("severity isn't low, medium, high or critical"));
    }
    Ok(())
}

/// The fix may add three lines and remove three, all in the blamed file. If the cause is in another repository,
/// it may change only files that aren't the project's own, such as the copy in node_modules.
/// It must fit the code without the finding's test, so it can't change that test.
fn check_fix(image: &str, fix: &Path, test: &Path, file: &str, upstream: bool) -> Result<()> {
    let stat = git(
        image,
        &["apply", "--check", "--numstat", "--summary", "-z", "-"],
        File::open(fix)?.into(),
    )
    .map_err(|_| refused("the fix isn't a patch for this code"))?;
    let stat = String::from_utf8_lossy(&stat);
    // Git names new, deleted and renamed files after the last count.
    let (changes, summary) = stat.rsplit_once('\0').unwrap_or_default();
    if !summary.is_empty() {
        return Err(refused("the fix does more than change lines"));
    }
    let (mut added, mut removed) = (0, 0);
    for change in changes.split('\0') {
        let mut parts = change.splitn(3, '\t');
        // A file that isn't text has no count.
        let mut count = || parts.next().and_then(|n| n.parse().ok()).unwrap_or(4);
        added += count();
        removed += count();
        if added > 3 || removed > 3 {
            return Err(refused("the fix adds or removes more than three lines"));
        }
        let path = parts.next().unwrap_or_default();
        if upstream && !git(image, &["ls-tree", "HEAD", "--", path], Stdio::null())?.is_empty() {
            return Err(refused(&format!(
                "the fix changes {path}, which isn't upstream's"
            )));
        }
        if !upstream && path != file {
            return Err(refused(&format!("the fix changes {path}, not only {file}")));
        }
        // Git looks for the lines around a change, so in one file the fix could move the test, or the test the fix.
        let (fix, test) = (fs::read(fix)?, fs::read(test)?);
        let apply = |patches: [&[u8]; 3]| {
            let script = r#"git apply - 2>/dev/null && cksum <"$1""#;
            run(image, "1g", patches.concat(), script, path)
        };
        if apply([&fix, b"\n", &test])?.1 != apply([&test, b"\n", &fix])?.1 {
            return Err(refused(&format!(
                "the fix and the test are too close together in {path}"
            )));
        }
    }
    Ok(())
}

fn text<'a>(json: &'a Map<String, Value>, field: &str) -> Result<&'a str> {
    json.get(field)
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty() && !text.contains('\0'))
        .map(|text| text.trim_end_matches('\n'))
        .ok_or_else(|| refused(&format!("{field} is missing, or isn't text")))
}

fn git(image: &str, args: &[&str], input: Stdio) -> Result<Vec<u8>> {
    let output = Command::new("docker")
        .args([
            "run",
            "--rm",
            "-i",
            "--pull",
            "never",
            "--network",
            "none",
            "--entrypoint",
            "git",
            image,
        ])
        .args(args)
        .stdin(input)
        .output()
        .map_err(|error| format!("docker: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }
    Ok(output.stdout)
}

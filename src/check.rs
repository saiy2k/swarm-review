//! A finding is a folder with finding.json, test.patch and sometimes fix.patch.
//! finding.schema.json describes finding.json, and the check uses it.

use crate::reproduce::{Result, check_patch, contains, own_tests, refused, reproduce, run};
use serde_json::{Map, Value};
use std::{
    fs::{self, File},
    path::Path,
    process::{Command, Stdio},
};

/// Without a finding, only the project's own tests run.
pub fn check_image(image: &str) -> Result<&'static str> {
    match own_tests(image)? {
        Some(true) => Ok("OWN_TESTS_PASS"),
        Some(false) => Ok("COULDNT_RUN"),
        None => Err(refused(
            "the image has no label for the project's own tests",
        )),
    }
}

pub fn check(image: &str, finding: &Path) -> Result<&'static str> {
    let json = fs::read(finding.join("finding.json")).unwrap_or_default();
    // Windows programs can start a file with a byte order mark.
    let json = json.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&json);
    let json: Map<String, Value> = serde_json::from_slice(json)
        .map_err(|_| refused("finding.json is missing, or isn't one JSON object"))?;
    let json = Value::Object(json);
    let schema = serde_json::from_str(include_str!("../prompts/finding.schema.json"))?;
    jsonschema::validator_for(&schema)?
        .validate(&json)
        .map_err(|error| {
            let field = error.instance_path().as_str().trim_start_matches('/');
            // Without the value, which can be long.
            let reason = error.masked();
            refused(format!("{field}: {reason}").trim_start_matches(": "))
        })?;
    // To JSON Schema, 9042.0 is an integer too.
    let reports = json["reports"].as_array().into_iter().flatten();
    if reports
        .chain([&json["line"]])
        .any(|number| !number.is_u64())
    {
        return Err(refused(
            "line and reports must be whole numbers, in digits only",
        ));
    }
    let text = |field: &str| {
        json[field]
            .as_str()
            .unwrap_or_default()
            .trim_end_matches('\n')
    };
    let (commit, file, code) = (text("commit"), text("file"), text("code"));
    let (command, failure) = (text("command"), text("failure"));
    let line = json["line"].as_u64().unwrap_or_default() as usize;
    let upstream = json.get("upstream").is_some();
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

    let answer = reproduce(image, &patch, command, failure, fix)?;
    if let Some(fix) = fix.filter(|_| answer == "FAILS_AS_CLAIMED") {
        // The test couldn't run with it, so it checked nothing.
        fs::remove_file(fix)?;
    }
    Ok(answer)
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

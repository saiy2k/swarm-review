//! A finding is a folder with finding.json and test.patch.
//! finding.schema.json describes finding.json, and the check here uses it.

use crate::answer::{Result, refused};
use serde_json::{Map, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub struct Finding {
    pub commit: String,
    pub file: String,
    pub line: usize,
    pub code: String,
    pub command: String,
    pub failure: String,
    pub test: PathBuf,
}

impl Finding {
    /// Refuses a finding with the wrong format. This doesn't need Docker.
    pub fn read(folder: &Path) -> Result<Self> {
        let json = fs::read(folder.join("finding.json")).unwrap_or_default();
        let json = parse(&json)?;
        let test = folder.join("test.patch");
        non_empty_file(&test)?;
        let text = |field: &str| {
            let text = json[field].as_str().unwrap_or_default();
            text.trim_end_matches('\n').to_owned()
        };
        Ok(Self {
            commit: text("commit"),
            file: text("file"),
            line: json["line"].as_u64().unwrap_or_default() as usize,
            code: text("code"),
            command: text("command"),
            failure: text("failure"),
            test,
        })
    }
}

pub fn non_empty_file(path: &Path) -> Result<()> {
    if !fs::metadata(path).is_ok_and(|file| file.is_file() && file.len() > 0) {
        return Err(refused(&format!(
            "{} isn't a file, or is empty",
            path.display()
        )));
    }
    Ok(())
}

/// Parse finding.json, and check it with the schema.
fn parse(json: &[u8]) -> Result<Value> {
    // Windows programs can start a file with a byte order mark.
    let json = json.strip_prefix(b"\xef\xbb\xbf").unwrap_or(json);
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
    Ok(json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, process};

    const GOOD: &str = r#"{"commit": "3f09c99", "file": "a.py", "line": 13, "code": "n = 1", "problem": "It is 2.", "command": "pytest", "failure": "3 == 4"}"#;

    #[test]
    fn files_that_are_refused() {
        let folder = env::temp_dir().join(format!("swarm-review-files-{}", process::id()));
        fs::create_dir(&folder).unwrap();
        let [text, empty, missing] = ["text", "empty", "missing"].map(|name| folder.join(name));
        fs::write(&text, "text").unwrap();
        fs::write(&empty, "").unwrap();
        let passes = non_empty_file(&text).is_ok();
        let refusals = [&empty, &missing, &folder].map(|path| (path, non_empty_file(path)));
        fs::remove_dir_all(&folder).unwrap();
        assert!(passes);
        for (path, result) in refusals {
            let reason = format!("REFUSED: {} isn't a file, or is empty", path.display());
            assert_eq!(result.unwrap_err().to_string(), reason);
        }
    }

    #[test]
    fn right_format() {
        assert_eq!(parse(GOOD.as_bytes()).unwrap()["line"], 13);
        assert!(parse(format!("\u{feff}{GOOD}").as_bytes()).is_ok());
        let optional_field = GOOD.replace(
            '{',
            r#"{"optional_field": "An extra field that the runner doesn't read is fine.", "#,
        );
        assert!(parse(optional_field.as_bytes()).is_ok());
    }

    #[test]
    fn wrong_format() {
        let not_one = "finding.json is missing, or isn't one JSON object";
        for (json, reason) in [
            (String::new(), not_one),
            ("[]".into(), not_one),
            (format!("{GOOD}{GOOD}"), not_one),
            (
                GOOD.replace("13", "\"13\""),
                "line: value is not of type \"integer\"",
            ),
            (
                GOOD.replace("13", "13.0"),
                "line and reports must be whole numbers, in digits only",
            ),
        ] {
            let error = parse(json.as_bytes()).unwrap_err().to_string();
            assert_eq!(error, format!("REFUSED: {reason}"));
        }
    }

    #[test]
    fn required_fields() {
        let good: Value = serde_json::from_str(GOOD).unwrap();
        let error = |json: Value| parse(json.to_string().as_bytes()).unwrap_err().to_string();
        let text = ["commit", "file", "code", "problem", "command", "failure"];
        for field in text.into_iter().chain(["line"]) {
            let mut json = good.clone();
            json.as_object_mut().unwrap().remove(field);
            let reason = format!("REFUSED: \"{field}\" is a required property");
            assert_eq!(error(json), reason);
        }
        for field in text {
            let mut json = good.clone();
            json[field] = 1.into();
            let reason = format!("REFUSED: {field}: value is not of type \"string\"");
            assert_eq!(error(json), reason);
        }
        for field in text {
            for empty in ["", " \n", "\0", "text\0"] {
                let mut json = good.clone();
                json[field] = empty.into();
                let reason = format!(
                    r#"REFUSED: {field}: value does not match "^[^\u0000]*[^\s\u0000][^\u0000]*$""#
                );
                assert_eq!(error(json), reason, "{empty:?}");
            }
        }
    }

    #[test]
    fn range_of_line() {
        let parse_line = |line: i64| parse(GOOD.replace("13", &line.to_string()).as_bytes());
        for line in [1, 999_999_999] {
            assert_eq!(parse_line(line).unwrap()["line"], line);
        }
        for (line, reason) in [
            (-1, "less than the minimum of 1"),
            (0, "less than the minimum of 1"),
            (
                1_000_000_000,
                "greater than or equal to the maximum of 1000000000",
            ),
        ] {
            let error = parse_line(line).unwrap_err().to_string();
            assert_eq!(error, format!("REFUSED: line: value is {reason}"));
        }
    }
}

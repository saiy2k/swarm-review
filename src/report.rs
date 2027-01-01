//! Saves a user's report from GitHub as report.md, with its pictures next to it, for a finder that can't open links.
//! Strangers wrote all of it.

use crate::{
    answer::{Answer, Result, refused},
    pictures::{download, save_pictures},
};
use serde_json::Value;
use std::{fs, path::Path, process::Command};

const QUERY: &str = "query($owner: String!, $name: String!, $number: Int!) {
  repository(owner: $owner, name: $name) { issue(number: $number) { title body } }
}";

pub fn fetch(repository: &str, issue: &str, folder: &Path) -> Result<Answer> {
    let (owner, name) = repository
        .split_once('/')
        .ok_or_else(|| refused("the repository isn't OWNER/NAME"))?;
    let number: u32 = issue
        .parse()
        .map_err(|_| refused("the issue isn't a number"))?;
    let output = Command::new("gh")
        .args(["api", "graphql", "-f", &format!("query={QUERY}")])
        .args(["-f", &format!("owner={owner}")])
        .args(["-f", &format!("name={name}")])
        .args(["-F", &format!("number={number}")])
        .output()
        .map_err(|error| format!("gh: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }
    let answer: Value = serde_json::from_slice(&output.stdout)?;
    let issue = &answer["data"]["repository"]["issue"];
    let field = |name: &str| {
        issue[name]
            .as_str()
            .ok_or("GitHub sent no title or no text")
    };
    let (title, text) = (field("title")?, field("body")?);
    // A new one, so that the files of two reports can't mix.
    fs::create_dir(folder).map_err(|error| refused(&format!("{}: {error}", folder.display())))?;
    let text = save_pictures(text, folder, download)?;
    fs::write(folder.join("report.md"), format!("# {title}\n\n{text}\n"))?;
    Ok(Answer::Saved)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All of this is refused before `gh` starts. tests/replays.rs has the rest, with a stand-in for `gh`.
    #[test]
    fn what_is_refused() {
        let no_repository = "the repository isn't OWNER/NAME";
        let no_number = "the issue isn't a number";
        for (repository, issue, reason) in [
            ("", "1", no_repository),
            ("owner", "1", no_repository),
            ("owner/name", "", no_number),
            ("owner/name", "one", no_number),
            ("owner/name", "-1", no_number),
            ("owner/name", "1.5", no_number),
        ] {
            let error = fetch(repository, issue, Path::new("no-such-folder/report"));
            let error = error.err().unwrap().to_string();
            assert_eq!(error, format!("REFUSED: {reason}"), "{repository} {issue}");
        }
    }
}

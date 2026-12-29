//! Saves a user's report from GitHub as report.md, with its pictures next to it, for a finder that can't open links.
//! Strangers wrote all of it.

use crate::reproduce::{Result, refused};
use regex::Regex;
use serde_json::Value;
use std::{
    collections::HashMap,
    fs,
    io::Read,
    path::Path,
    process::{Command, Stdio},
};

/// The only address that pictures are loaded from. Anyone can open these, without signing in.
const ATTACHED: &str = "https://github.com/user-attachments/assets/";
/// GitHub's own limit for a picture.
const MAX_SIZE: usize = 10 << 20;
const MAX_PICTURES: usize = 10;

/// GitHub lists the first version as an edit too, but only once there is a second one.
const QUERY: &str = "query($owner: String!, $name: String!, $number: Int!) {
  repository(owner: $owner, name: $name) { issue(number: $number) {
    title body author { login }
    edits: userContentEdits(last: 100) { nodes { at: editedAt by: editor { login } diff } }
    comments(first: 100) { nodes { at: createdAt by: author { login } } }
    renames: timelineItems(first: 100, itemTypes: RENAMED_TITLE_EVENT) {
      nodes { ... on RenamedTitleEvent { at: createdAt by: actor { login } previousTitle } }
    }
    deleted: timelineItems(first: 100, itemTypes: COMMENT_DELETED_EVENT) {
      nodes { ... on CommentDeletedEvent { at: createdAt } }
    }
  } }
}";

pub fn fetch(repository: &str, issue: &str, folder: &Path) -> Result<&'static str> {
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
    let (title, text) = own_version(issue)
        .ok_or_else(|| refused("GitHub has no version that is surely the reporter's own"))?;
    // GitHub doesn't say when it was written, so own_version can't take it into account.
    for comment in issue["deleted"]["nodes"].as_array().into_iter().flatten() {
        let at = comment["at"].as_str().unwrap_or_default();
        eprintln!(
            "Warning: a comment was deleted at {at}. If the reporter edited the report after that comment was written, the edit can give the answer away."
        );
    }
    // A new one, so that the files of two reports can't mix.
    fs::create_dir(folder).map_err(|error| refused(&format!("{}: {error}", folder.display())))?;
    let text = save_pictures(text, folder, download)?;
    fs::write(folder.join("report.md"), format!("# {title}\n\n{text}\n"))?;
    Ok("SAVED")
}

/// The title and text as the reporter last left them before anyone else edited or commented.
/// Later versions can give the cause away.
fn own_version(issue: &Value) -> Option<(&str, &str)> {
    let list = |name: &str| issue[name]["nodes"].as_array().into_iter().flatten();
    // GitHub gives null for every deleted account, so null can be anyone.
    let reporter = |event: &Value| !event["by"].is_null() && event["by"] == issue["author"];
    // All times are in the same format, so they sort as text.
    let end = list("edits")
        .chain(list("comments"))
        .chain(list("renames"))
        .filter(|event| !reporter(event))
        // The query asks for 100 of each, and the next one can be by someone else.
        .chain(list("comments").nth(99))
        .chain(list("renames").nth(99))
        .filter_map(|event| event["at"].as_str())
        .min();
    let own = |event: &&Value| {
        reporter(event) && end.is_none_or(|end| event["at"].as_str().is_some_and(|at| at < end))
    };
    let title = list("renames")
        .find(|event| !own(event))
        .map_or(&issue["title"], |event| &event["previousTitle"]);
    let text = match list("edits").count() {
        0 => &issue["body"],
        // These are the oldest 100, so the reporter's last one can be missing.
        100 => return None,
        // The newest comes first. If it was deleted from the history, it has no text, and the report is refused.
        _ => &list("edits").find(own)?["diff"],
    };
    Some((title.as_str()?, text.as_str()?))
}

/// Save the pictures, and put each one's file name where its address was. If there is none, say why after the address.
fn save_pictures(
    text: &str,
    folder: &Path,
    load: impl Fn(&str) -> Result<Vec<u8>>,
) -> Result<String> {
    // Markdown, HTML, and any other link to an attachment. GitHub writes a video as a bare link.
    let address = Regex::new(
        r#"(?i)!\[[^\]]*\]\(\s*<?([^\s<>)]+)|<img\b[^>]*?\ssrc\s*=\s*["']?([^\s"'>]+)|(https://github\.com/user-attachments/assets/[0-9a-f-]+(?:[/?#][^\s<>"')\]]+)?)"#,
    )?;
    // What goes where each attachment's address was. The same one can be in the text twice.
    let mut places: HashMap<&str, String> = HashMap::new();
    let mut saved = String::new();
    let mut end = 0;
    for found in address.captures_iter(text) {
        let Some(address) = found.iter().skip(1).flatten().next() else {
            continue;
        };
        saved += &text[end..address.start()];
        end = address.end();
        let address = address.as_str();
        let not_saved = |reason: &str| format!("{address} [not saved: {reason}]");
        if !is_attached(address) {
            saved += &not_saved(&format!("it isn't at {ATTACHED}"));
        } else if let Some(place) = places.get(address) {
            saved += place;
        } else if places.len() == MAX_PICTURES {
            saved += &not_saved(&format!("only the first {MAX_PICTURES} are"));
        } else {
            let number = places.len() + 1;
            let place = match load(address).and_then(|content| Ok((kind(&content)?, content))) {
                Ok((kind, content)) => {
                    let file = format!("picture-{number}.{kind}");
                    fs::write(folder.join(&file), content)?;
                    file
                }
                Err(reason) => {
                    eprintln!("Picture {number}: {reason}");
                    not_saved(&reason.to_string())
                }
            };
            saved += &place;
            places.insert(address, place);
        }
    }
    Ok(saved + &text[end..])
}

fn is_attached(address: &str) -> bool {
    address
        .strip_prefix(ATTACHED)
        .is_some_and(|id| id.len() == 36 && id.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-'))
}

/// A picture's type, from its content.
fn kind(content: &[u8]) -> Result<&'static str> {
    let kind = match content {
        [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n', ..] => "png",
        [0xff, 0xd8, 0xff, ..] => "jpg",
        [b'G', b'I', b'F', b'8', b'7' | b'9', b'a', ..] => "gif",
        [b'R', b'I', b'F', b'F', ..] if content.get(8..12) == Some(b"WEBP") => "webp",
        _ => return Err("it isn't a PNG, JPEG, GIF or WebP picture".into()),
    };
    if content.len() > MAX_SIZE {
        return Err(format!("it is bigger than {} MB", MAX_SIZE >> 20).into());
    }
    Ok(kind)
}

/// Stops just after the size limit.
fn download(address: &str) -> Result<Vec<u8>> {
    // GitHub sends each attachment on to its storage, which is one redirect.
    let mut curl = Command::new("curl")
        // Without the user's own settings, which can add a sign-in.
        .args(["-q", "-sSfL", "--max-redirs", "1", "--proto", "=https"])
        .args(["--max-time", "60", address])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("curl: {error}"))?;
    let mut content = Vec::new();
    // This closes the pipe, which ends curl.
    let output = curl.stdout.take().unwrap();
    output.take(MAX_SIZE as u64 + 1).read_to_end(&mut content)?;
    if !curl.wait()?.success() && content.len() <= MAX_SIZE {
        return Err("it didn't load".into());
    }
    Ok(content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::{env, process};

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

    fn attached(number: u32) -> String {
        format!("{ATTACHED}00000000-0000-0000-0000-{number:012}")
    }

    fn event(at: u32, by: &str, text: &str) -> Value {
        let at = format!("2026-10-22T20:13:{at:02}Z");
        json!({"at": at, "by": {"login": by}, "diff": text, "previousTitle": text})
    }

    /// The reporter is ann, and GitHub lists the newest edit first.
    fn issue(edits: &[Value], comments: &[Value], renames: &[Value]) -> Value {
        json!({
            "title": "last title", "body": "last text", "author": {"login": "ann"},
            "edits": {"nodes": edits}, "comments": {"nodes": comments}, "renames": {"nodes": renames},
        })
    }

    #[test]
    fn version_of_the_report() {
        let edits = [
            event(30, "ann", "third"),
            event(20, "ann", "second"),
            event(10, "ann", "first"),
        ];
        let by_bob = [
            event(30, "ann", "third"),
            event(20, "bob", "second"),
            event(10, "ann", "first"),
        ];
        let text = |edits: &[Value], comments: &[Value], renames: &[Value]| {
            own_version(&issue(edits, comments, renames)).map(|(_, text)| text.to_string())
        };
        let is = |text: &str| Some(text.to_string());
        assert_eq!(text(&[], &[], &[]), is("last text"));
        assert_eq!(text(&[], &[event(20, "bob", "")], &[]), is("last text"));
        assert_eq!(text(&edits, &[], &[]), is("third"));
        assert_eq!(
            text(&edits, &[event(15, "ann", ""), event(25, "bob", "")], &[]),
            is("second")
        );
        assert_eq!(text(&edits, &[event(20, "bob", "")], &[]), is("first"));
        assert_eq!(text(&edits, &[], &[event(15, "bob", "")]), is("first"));
        let by_ann = vec![event(15, "ann", ""); 100];
        assert_eq!(text(&edits, &by_ann[..99], &[]), is("third"));
        assert_eq!(text(&edits, &by_ann, &[]), is("first"));
        assert_eq!(text(&edits, &[], &by_ann), is("first"));
        assert_eq!(text(&by_ann, &[], &[]), None);
        let tie = [event(10, "ann", "newer"), event(10, "ann", "older")];
        assert_eq!(text(&tie, &[], &[]), is("newer"));
        assert_eq!(text(&by_bob, &[], &[]), is("first"));
        assert_eq!(text(&by_bob[..2], &[], &[]), None);

        let mut deleted = edits.clone();
        deleted[0]["diff"] = Value::Null;
        assert_eq!(text(&deleted, &[], &[]), None);

        let mut gone = issue(&edits, &[], &[]);
        gone["author"] = Value::Null;
        assert_eq!(own_version(&gone), None);
        gone["edits"]["nodes"] = json!([]);
        assert_eq!(own_version(&gone), Some(("last title", "last text")));
    }

    #[test]
    fn title_of_the_report() {
        let title = |comments: &[Value], renames: &[Value]| {
            own_version(&issue(&[], comments, renames))
                .unwrap()
                .0
                .to_string()
        };
        let renames = [
            event(10, "ann", "first"),
            event(20, "bob", "second"),
            event(30, "ann", "third"),
        ];
        assert_eq!(title(&[], &[]), "last title");
        assert_eq!(title(&[], &renames[..1]), "last title");
        assert_eq!(title(&[], &renames), "second");
        assert_eq!(title(&[event(5, "bob", "")], &renames), "first");
    }

    #[test]
    fn pictures_in_the_text() {
        let folder = env::temp_dir().join(format!("swarm-review-{}", process::id()));
        fs::create_dir(&folder).unwrap();
        let [a, b, c, d] = [1, 2, 3, 4].map(attached);
        let text = format!(
            "One\n<img width=\"590\" alt=\"Image\" src=\"{a}\" />\n![Two]({b})\n{c}\nSee {d}.\n\
            `<img src=\"a.png\">` {a}?b [log](https://github.com/user-attachments/files/1/log.txt)"
        );
        let saved = save_pictures(&text, &folder, |address| match address {
            _ if address == a => Ok(PNG.into()),
            _ if address == b => Ok(b"\xff\xd8\xff\xe0".into()),
            _ if address == c => Err("it didn't load".into()),
            _ => Ok(b"\0\0\0\x20ftypmp42".into()),
        });
        let png = fs::read(folder.join("picture-1.png"));
        let jpg = fs::read(folder.join("picture-2.jpg"));
        // One that links to itself, ten that aren't attached, and ten more that are.
        let many = format!("[![x]({a})]({a})")
            + &"![](a.png)".repeat(10)
            + &(2..12).map(attached).collect::<Vec<_>>().join(" ");
        let many = save_pictures(&many, &folder, |_| Ok(b"GIF89a".into()));
        fs::remove_dir_all(&folder).unwrap();
        assert_eq!(
            saved.unwrap(),
            format!(
                "One\n<img width=\"590\" alt=\"Image\" src=\"picture-1.png\" />\n![Two](picture-2.jpg)\n\
                {c} [not saved: it didn't load]\nSee {d} [not saved: it isn't a PNG, JPEG, GIF or WebP picture].\n\
                `<img src=\"a.png [not saved: it isn't at {ATTACHED}]\">` {a}?b [not saved: it isn't at {ATTACHED}] \
                [log](https://github.com/user-attachments/files/1/log.txt)"
            )
        );
        assert_eq!(png.unwrap(), PNG);
        assert_eq!(jpg.unwrap(), b"\xff\xd8\xff\xe0");
        let many = many.unwrap();
        assert!(many.starts_with("[![x](picture-1.gif)](picture-1.gif)![](a.png [not saved: "));
        let end = format!(
            " picture-10.gif {} [not saved: only the first 10 are]",
            attached(11)
        );
        assert!(many.ends_with(&end));
    }

    #[test]
    fn pictures_that_are_refused() {
        let sized = |size| [PNG, &vec![0; size - PNG.len()]].concat();
        assert_eq!(kind(&sized(MAX_SIZE)).unwrap(), "png");
        assert_eq!(
            kind(&sized(MAX_SIZE + 1)).unwrap_err().to_string(),
            "it is bigger than 10 MB"
        );
        assert_eq!(kind(b"RIFF\0\0\0\0WEBP").unwrap(), "webp");
        for wrong in [
            "",
            "Not Found",
            "<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
            "RIFF\0\0\0\0WAVE",
        ] {
            let reason = kind(wrong.as_bytes()).unwrap_err().to_string();
            assert_eq!(
                reason, "it isn't a PNG, JPEG, GIF or WebP picture",
                "{wrong}"
            );
        }
        for address in [
            "https://example.com/a.png",
            "../code/logo.png",
            ATTACHED,
            &attached(1).replace("https", "http"),
            &attached(1).replace("github.com", "github.com.example.com"),
            &format!("{ATTACHED}../../a/b/raw/main/c.png"),
            &format!("{}?b", attached(1)),
        ] {
            assert!(!is_attached(address), "{address}");
        }
    }
}

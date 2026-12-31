//! Saves a user's report from GitHub as report.md, with its pictures next to it, for a finder that can't open links.
//! Strangers wrote all of it.

use crate::reproduce::{Answer, Result, refused};
use regex::Regex;
use serde_json::Value;
use std::{
    collections::HashMap,
    fs,
    io::Read,
    path::Path,
    process::{Command, Stdio},
};

/// Where GitHub keeps attached pictures. Anyone can open these, without signing in.
const ATTACHED: &str = "https://github.com/user-attachments/assets/";
/// Where it kept them until 2024. ROADMAP.md says when to take this out.
const ATTACHED_BEFORE: &str = r"^https://(user-images\.githubusercontent\.com/[0-9]+/[0-9]+-[0-9a-f-]{36}\.[A-Za-z]+|github\.com/[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+/assets/[0-9]+/[0-9a-f-]{36})$";
/// GitHub's own limit for a picture.
const MAX_SIZE: usize = 10 << 20;
const MAX_PICTURES: usize = 10;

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
            saved += &not_saved("it isn't attached on GitHub");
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
        || Regex::new(ATTACHED_BEFORE).is_ok_and(|before| before.is_match(address))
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
    use std::{env, process};

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

    fn attached(number: u32) -> String {
        format!("{ATTACHED}00000000-0000-0000-0000-{number:012}")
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
                `<img src=\"a.png [not saved: it isn't attached on GitHub]\">` {a}?b [not saved: it isn't attached on GitHub] \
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
        let id = "94a2f9ad-3c30-49cb-a1d1-3a82ed9955bd";
        let before = [
            format!("https://user-images.githubusercontent.com/1/2-{id}.png"),
            format!("https://github.com/BlueWallet/BlueWallet/assets/1/{id}"),
        ];
        for address in &before {
            assert!(is_attached(address), "{address}");
        }
        for address in [
            &before[0].replace(".com", ".com.example.com"),
            &format!("{}/../../c.png", before[1]),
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

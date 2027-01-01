//! What a finding's patches may do.

use crate::{
    answer::{Result, refused},
    docker::{git_in_image, run, stopped},
};
use std::{
    fs::{self, File},
    path::Path,
    process::Stdio,
};

pub fn non_empty_file(path: &Path) -> Result<()> {
    if !fs::metadata(path).is_ok_and(|file| file.is_file() && file.len() > 0) {
        return Err(refused(&format!(
            "{} isn't a file, or is empty",
            path.display()
        )));
    }
    Ok(())
}

/// The fix may add three lines and remove three, all in the blamed file. If the cause is in another repository,
/// it may change only files that aren't the project's own, such as the copy in node_modules.
/// It must fit the code without the finding's test, so it can't change that test.
/// False if Docker failed.
pub fn check_fix(image: &str, fix: &Path, test: &Path, file: &str, upstream: bool) -> Result<bool> {
    let Some(stat) = git_in_image(
        image,
        &["apply", "--check", "--numstat", "--summary", "-z", "-"],
        File::open(fix)?.into(),
    )
    .map_err(|_| refused("the fix isn't a patch for this code"))?
    else {
        return Ok(false);
    };
    let stat = String::from_utf8_lossy(&stat);
    // Git names new, deleted and renamed files after the last count.
    let (changes, summary) = stat.rsplit_once('\0').unwrap_or_default();
    if !summary.is_empty() {
        return Err(refused("the fix does more than change lines"));
    }
    let (mut added, mut removed) = (0, 0);
    for change in changes.split('\0') {
        let (more_added, more_removed, path) = parse_change(change);
        added += more_added;
        removed += more_removed;
        if added > 3 || removed > 3 {
            return Err(refused("the fix adds or removes more than three lines"));
        }
        if upstream {
            let Some(own) = git_in_image(image, &["ls-tree", "HEAD", "--", path], Stdio::null())?
            else {
                return Ok(false);
            };
            if !own.is_empty() {
                return Err(refused(&format!(
                    "the fix changes {path}, which isn't upstream's"
                )));
            }
        }
        if !upstream && path != file {
            return Err(refused(&format!("the fix changes {path}, not only {file}")));
        }
        if !check_order(image, fix, test, path)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The lines added, the lines removed, and the file, from one part of what `git apply --numstat -z` prints.
fn parse_change(change: &str) -> (i32, i32, &str) {
    let mut parts = change.splitn(3, '\t');
    // A file that isn't text has no count.
    let mut count = || parts.next().and_then(|n| n.parse().ok()).unwrap_or(4);
    let (added, removed) = (count(), count());
    (added, removed, parts.next().unwrap_or_default())
}

/// Git looks for the lines around a change, so in one file the fix could move the test, or the test the fix.
/// The file must come out the same whichever is applied first. False if Docker failed.
fn check_order(image: &str, fix: &Path, test: &Path, path: &str) -> Result<bool> {
    let (fix, test) = (fs::read(fix)?, fs::read(test)?);
    let script = r#"git apply - 2>/dev/null && cksum <"$1""#;
    let mut results = Vec::new();
    for patches in [[&fix[..], b"\n", &test], [&test, b"\n", &fix]] {
        let (code, output) = run(image, "1g", patches.concat(), script, path)?;
        if stopped(code) {
            eprintln!("{}", String::from_utf8_lossy(&output).trim_end());
            return Ok(false);
        }
        results.push(output);
    }
    if results[0] != results[1] {
        return Err(refused(&format!(
            "the fix and the test are too close together in {path}"
        )));
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, process};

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
    fn changes_from_git() {
        assert_eq!(parse_change("1\t2\tsrc/a.py"), (1, 2, "src/a.py"));
        assert_eq!(parse_change("0\t3\ta\tb.py"), (0, 3, "a\tb.py"));
        // Too many, so a picture is refused.
        assert_eq!(parse_change("-\t-\tlogo.png"), (4, 4, "logo.png"));
        assert_eq!(parse_change(""), (4, 4, ""));
    }
}

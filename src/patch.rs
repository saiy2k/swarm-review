//! Checks the file of a finding's patch.

use crate::answer::{Result, refused};
use std::{fs, path::Path};

pub fn non_empty_file(path: &Path) -> Result<()> {
    if !fs::metadata(path).is_ok_and(|file| file.is_file() && file.len() > 0) {
        return Err(refused(&format!(
            "{} isn't a file, or is empty",
            path.display()
        )));
    }
    Ok(())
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
}

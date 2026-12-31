//! The image's label called test has the command that runs the project's own tests.

use crate::{
    answer::Result,
    docker::{Labels, run},
};
use std::io::{self, Write};

/// Whether the project's own tests pass. None if the image has no label for them.
pub fn own_tests(image: &str) -> Result<Option<bool>> {
    let labels = Labels::read(image)?;
    let Some(own) = labels.test() else {
        return Ok(None);
    };
    let script = r#"exec sh -c "$1" </dev/null 2>&1"#;
    let (code, output) = run(image, labels.memory(), Vec::new(), script, own)?;
    println!("[swarm-review] The project's own tests");
    io::stdout().write_all(&output)?;
    if code != 0 {
        println!("The project's own tests fail, so a new failure proves nothing.");
    }
    Ok(Some(code == 0))
}

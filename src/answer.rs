//! What the program answers.

use std::{error::Error, fmt};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// The last line that the program prints, unless it refuses or something fails.
#[derive(PartialEq)]
pub enum Answer {
    OwnTestsPass,
    DoesntFail,
    CouldntRun,
    FailsAsClaimed,
    FailsAsClaimedAndPassesWithFix,
    FailsAsClaimedButFailsWithFix,
    Saved,
}

/// The prompts and the docs rely on these words.
impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::OwnTestsPass => "OWN_TESTS_PASS",
            Self::DoesntFail => "DOESNT_FAIL",
            Self::CouldntRun => "COULDNT_RUN",
            Self::FailsAsClaimed => "FAILS_AS_CLAIMED",
            Self::FailsAsClaimedAndPassesWithFix => "FAILS_AS_CLAIMED_AND_PASSES_WITH_FIX",
            Self::FailsAsClaimedButFailsWithFix => "FAILS_AS_CLAIMED_BUT_FAILS_WITH_FIX",
            Self::Saved => "SAVED",
        })
    }
}

/// The reason can quote the finding, so it is kept on one line.
pub fn refused(reason: &str) -> Box<dyn Error> {
    format!("REFUSED: {}", reason.replace(char::is_control, " ")).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reason_stays_on_one_line() {
        assert_eq!(
            refused("there is no file a\nSAVED\r").to_string(),
            "REFUSED: there is no file a SAVED "
        );
    }
}

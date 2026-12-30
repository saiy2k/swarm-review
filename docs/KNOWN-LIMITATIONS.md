# Known limitations

Problems that can happen, but that we leave on purpose, and why.

- `fetch` skips a picture at one of GitHub's older addresses, and doesn't say so, if the address is in an ordinary link or stands alone. On 30 December 2026, no open issue of BlueWallet had such a picture. The only four were in two closed issues from 2019.
- If a report has a stray `![`, `fetch` leaves out the pictures between it and the next `](`, and doesn't say so. On 30 December 2026, this was in none of BlueWallet's issues.
- `fetch` builds the search pattern for GitHub's older addresses again for each address that isn't at the new one. It costs a little time and does no harm.
- `fetch` also says `SAVED` if curl is missing. We install curl wherever we run it.
- If a link's address has a picture's address inside it, `fetch` replaces that part too. If `.png` follows a picture's address, the file name in `report.md` ends in `.png.png`. On 30 December 2026, neither was in any of BlueWallet's issues.
- `fetch` accepts a file with only the start of a picture, if it was uploaded like that. It is rare, and we can't do anything about it.
- If a file is over the size limit, curl prints a write error before `fetch` gives the right reason. The right reason still comes last.
- `fetch` also says `SAVED` if the internet goes down after it read the report. That is a short moment, and it didn't happen in six runs on real issues. `report.md` says which pictures are missing, and why.
- `fetch` doesn't say why it left out a picture that is in Markdown's reference style and isn't attached on GitHub, or one whose address is in the title. On 30 December 2026, neither was in any of BlueWallet's 1,758 issues.
- `reproduce` says that the test doesn't pass with the fix if the fix isn't a patch at all. This needs someone to run `reproduce` by hand: findings go through `check`, which refuses such a fix.
- The format check accepts a text in `finding.json` that is only the rare line break U+0085. An agent has no reason to write that, and whoever reads the finding sees that the text is empty.
- In the beta, an `ALREADY_FIXED` comment can wait for the weekly limit. If the project undoes the fix in the meantime, the comment is wrong. That is rare: on 30 December 2026, only 5 of BlueWallet's 917 commits of the past year mentioned a revert. The comment names the commit or pull request of the fix, so anyone can check it.
- `review.sh` reads the names of the reviewers as patterns, so it refuses a name like `g.*` only after the models ran. The names are plain words from a list in the script, and any other plain word is refused at once.
- If `review.sh` is killed with SIGKILL, or any signal stops it where `/bin/sh` is dash, its temporary folder stays behind, and the answers and `private.md` stay locked. We run it on a Mac, where it cleans up after the usual signals, and its next run unlocks the files.
- The pipe that takes Fable's answer isn't locked like the saved answers, so another reviewer could read from it while Claude sends the answer. It would have to look for a folder with a random name, and read at just that moment.
- If `verdicts.md` has no newline at its end, `review.sh` joins its last row with the first row of `private.md`, so the wrong reviewer can get that row, and `discuss` can miss an open one. In the three reviews that we still had on 30 December 2026, the newline was always there. The search for open rows at the end of SKILL.md still finds the one that `discuss` missed.
- `review.sh check` creates the review files, and unlocks the answers if it runs during another run. The new files are empty, and SKILL.md runs `check` only once the reviewers are done.
- `review.sh check` says that the last commit was reviewed, also if one of the reviewers failed twice on it. In the nine `find` runs that we still had on 30 December 2026, no reviewer had failed, and `find` itself says who did.

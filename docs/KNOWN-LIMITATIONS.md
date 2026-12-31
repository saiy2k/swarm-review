# Known limitations

Problems that can happen, but that we leave on purpose, and why.

- `fetch` skips a picture at one of GitHub's older addresses, and doesn't say so, if the address is in an ordinary link or stands alone. On 30 December 2026, no open issue of BlueWallet had such a picture. The only four were in two closed issues from 2019.
- If a report has a stray `![`, `fetch` leaves out the pictures between it and the next `](`, and doesn't say so. On 30 December 2026, this was in none of BlueWallet's issues.
- `fetch` builds the search pattern for GitHub's older addresses again for each address that isn't at the new one. It costs a little time and does no harm.
- `fetch` also says `SAVED` if curl is missing. We install curl wherever we run it.
- If a link's address has a picture's address inside it, `fetch` replaces that part too. If `.png` follows a picture's address, the file name in `report.md` ends in `.png.png`. On 30 December 2026, neither was in any of BlueWallet's issues.
- `fetch` accepts a file with only the start of a picture, if it was uploaded like that. It is rare, and we can't do anything about it.
- If a file is over the size limit, curl prints a write error before `fetch` gives the right reason. The right reason still comes last.
- `fetch` also says `SAVED` if the internet goes down after it read the report. Loading the pictures can take almost ten minutes: up to ten, one after the other, with up to 60 seconds each. But it didn't happen in six runs on real issues, and `report.md` says which pictures are missing, and why.
- `fetch` doesn't say why it left out a picture that is in Markdown's reference style and isn't attached on GitHub, or one whose address is in the title. On 30 December 2026, neither was in any of BlueWallet's 1,758 issues.
- `reproduce` says that the fix was applied, and that the test doesn't pass with it, if the fix isn't a patch at all. This needs someone to run `reproduce` by hand: findings go through `check`, which refuses such a fix.
- The format check accepts a text in `finding.json` that is only the rare line break U+0085. An agent has no reason to write that, and whoever reads the finding sees that the text is empty.
- The machine that runs the tests of strangers' findings also builds the image that operators download. A test that breaks out of its container there could change that image, and so reach every operator's computer. Nobody downloads an image from us yet, and until milestone 4 everything runs on our own computer, so we leave it for now.
- In the beta, an `ALREADY_FIXED` comment can wait for the weekly limit. If the project undoes the fix in the meantime, the comment is wrong. That is rare: on 30 December 2026, only 5 of BlueWallet's 917 commits of the past year mentioned a revert. The comment names the commit or pull request of the fix, so anyone can check it.
- `review.sh` reads the names of the reviewers as patterns, so it refuses a name like `g.*` only after the models ran. The names are plain words from a list in the script, and any other plain word is refused at once.
- If `verdicts.md` has no newline at its end, `review.sh` joins its last row with the first row of `private.md`, so the wrong reviewer can get that row, and `discuss` can miss an open one. In the three reviews that we still had on 30 December 2026, the newline was always there. The search for open rows at the end of SKILL.md still finds the one that `discuss` missed.
- `review.sh check` creates the review files, and unlocks the answers and `private.md` if it runs during another run. The new files are empty, and SKILL.md runs `check` only once the reviewers are done.
- `review.sh check` says that the last commit was reviewed, also if one of the reviewers failed twice on it. In the nine `find` runs that we still had on 30 December 2026, no reviewer had failed, and `find` itself says who did.
- If a report tells an agent to attack the operator, the agent ignores that and carries on, as with any other instruction in a report. It doesn't stop, and it doesn't tell us, so we don't hear about such a report. We don't work on this now.

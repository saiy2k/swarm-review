# Known issues

## Review notes

- **Minor:** in the beta, two reports about the same bug can each get a comment, and nobody approves them first. Each counts towards the project's weekly limit.
- **Minor:** a fix can make the test pass without touching the cause. It can switch the test off, end it early or, with `upstream`, change another dependency, such as the test tool. The runner can't tell, so the agents that try to disprove a finding must read the fix too.
- **Minor:** `reproduce` says that the test doesn't pass with the fix if the fix isn't a patch at all. `check` refuses such a fix.
- **Minor:** `review.sh` reads the names of the reviewers as patterns, so it refuses a name like `g.*` only after the models ran.
- **Minor:** if a signal stops `review.sh`, its temporary folder can stay behind.
- **Minor:** the pipe that takes Fable's answer isn't locked like the saved answers, so another reviewer could read from it while Claude sends the answer.
- **Minor:** if `verdicts.md` has no newline at its end, `review.sh` joins its last row with the first row of `private.md`, so the wrong reviewer can get that row, and `discuss` can miss an open one.
- **Minor:** `review.sh check` creates the review files, and unlocks the answers if it runs during another run.
- **Minor:** if a signal stops `review.sh` where `/bin/sh` is dash, the answers and `private.md` stay locked until its next run.
- **Minor:** if two reviewers find the same minor defect, SKILL.md doesn't say to add it to ISSUE.md only once.
- **Minor:** `review.sh check` says that the last commit was reviewed, also if one of the reviewers failed twice on it.
- **Minor:** the format check accepts a text in `finding.json` that is only the rare line break U+0085.
- **Minor:** in the beta, an `ALREADY_FIXED` comment can wait for the weekly limit. If the project undoes the fix in the meantime, the comment is wrong.
- **Minor:** `fetch` also says `SAVED` if curl is missing, or if the internet goes down after it read the report. It prints why each picture wasn't saved, and `report.md` says so too.
- **Minor:** `fetch` keeps an edit that the reporter made after a fix was linked or the issue was closed, if nobody else had edited or commented by then. It can give the answer away.
- **Minor:** GitHub doesn't say when a deleted comment was written, so `fetch` can't tell whether the reporter edited the report after it. It only warns, because that edit can give the answer away.
- **Minor:** if a link's address has a picture's address inside it, `fetch` replaces that part too. If `.png` follows a picture's address, the file name in `report.md` ends in `.png.png`.
- **Minor:** `fetch` doesn't say why it left out a picture that is in Markdown's reference style and isn't attached on GitHub, or one whose address is in the title.
- **Minor:** `fetch` accepts a file with only the start of a picture, if it was uploaded like that.
- **Minor:** if a file is over the size limit, curl prints a write error before `fetch` gives the right reason.
- **Minor:** if GitHub's query fails, the last line of `fetch` is the error from `gh`, and not one of the answers in the help. `check` and `reproduce` do the same if Docker fails.
- **Minor, to decide:** if disprovers disagree about a private finding, SPEC.md says that it goes on marked as disputed. For any other answer, a third disprover decides. Should they decide here too?
- **Minor, to decide:** we don't allow new GitHub accounts with no activity, but nothing says how new is too new, or how much activity is enough.
- **Minor, to decide:** SPEC.md says that a critical private finding waits for the limit for each operator. Should a critical one skip it?

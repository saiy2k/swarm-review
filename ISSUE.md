# Known issues

## Review notes

- **Minor:** BlueWallet's own tests failed in one of 20 runs, and passed when we ran them again. The finding then gets "couldn't run", although nothing is wrong with it.
- **Minor:** a fix can make the test pass without touching the cause. It can switch the test off, end it early or, with `upstream`, change another dependency, such as the test tool. The runner can't tell, so round 4's agents must read the fix too.
- **Minor:** with `upstream`, the form check refuses a fix to a copy that the project keeps in its own repository, such as in `vendor/`. The finding is accepted without the fix.
- **Minor:** `reproduce` says that the test doesn't pass with the fix if the fix isn't a patch at all. `check` refuses such a fix.
- **Minor:** if Docker fails just while the form check looks up `file` or tries the fix, the finding is refused, as if it were wrong.
- **Minor:** the form check doesn't look at `environment` in a finding without `reports`.
- **Minor:** `review.sh` reads the names of the reviewers as patterns, so it refuses a name like `g.*` only after the models ran.
- **Minor:** if a signal stops `review.sh`, its temporary folder can stay behind.
- **Minor:** the pipe that takes Fable's answer isn't locked like the saved answers, so another reviewer could read from it while Claude sends the answer.
- **Minor:** if `verdicts.md` has no newline at its end, `review.sh` joins its last row with the first row of `private.md`, so the wrong reviewer can get that row, and `discuss` can miss an open one.
- **Minor:** `review.sh check` creates the review files, and unlocks the answers if it runs during another run.
- **Minor:** if a signal stops `review.sh` where `/bin/sh` is dash, the answers and `private.md` stay locked until its next run.
- **Minor:** if two reviewers find the same minor defect, SKILL.md doesn't say to add it to ISSUE.md only once.
- **Minor:** `review.sh check` says that the last commit was reviewed, also if one of the reviewers failed twice on it.
- **Minor:** in TECH-DESIGN.md, the risk about fake issues covers only reports with a failing test, not the comments on reports that couldn't be reproduced.
- **Minor:** nothing in the settings file in TECH-DESIGN.md tells the maintainer that merging it also allows comments on reports that couldn't be reproduced.

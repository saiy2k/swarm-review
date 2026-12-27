# Known issues

## Review notes

- **Minor:** ARCHITECTURE.md still says that BlueWallet hasn't been built yet.
- **Minor:** only BlueWallet's own tests are held to one Jest worker. A finding's command that runs more than one test file can still run out of memory on a computer with more CPUs, so round 3a must tell the agent to run only its own.
- **Minor:** ROADMAP.md's table doesn't have what BlueWallet taught us yet. Jest starts more workers on a computer with more CPUs, and then runs out of memory. Some of BlueWallet's tests need recovery phrases that only its own CI has, and without them they skip themselves and still count as passed.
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

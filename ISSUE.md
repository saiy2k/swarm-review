# Known issues

## Review notes

- **Minor:** the stage 1 rule in PLAN.md about trying a different model still assumes two verifiers. If a third agent uses the same model as one of the first two, that model gets two of the three votes. It matters when round 4 is built.
- **Minor:** no round in ROADMAP.md builds the check for duplicates, which PLAN.md makes after Reproduce.
- **Minor:** FLOW.md leaves round 7 out for the form check, in the first chart's box, in both tables, and in the sentence about the other rounds.
- **Minor:** in ROADMAP.md, round 7's "It works when" cell has no test for the form check that moves into the server.
- **Minor:** `review.sh` reads the names of the reviewers as patterns, so it refuses a name like `g.*` only after the models ran.
- **Minor:** if a signal stops `review.sh`, its temporary folder can stay behind.
- **Minor:** the pipe that takes Fable's answer isn't locked like the saved answers, so another reviewer could read from it while Claude sends the answer.
- **Minor:** if `verdicts.md` has no newline at its end, `review.sh` joins its last row with the first row of `private.md`, so the wrong reviewer can get that row, and `discuss` can miss an open one.
- **Minor:** `review.sh check` creates the review files, and unlocks the answers if it runs during another run.
- **Minor:** if a signal stops `review.sh` where `/bin/sh` is dash, the answers and `private.md` stay locked until its next run.
- **Minor:** if two reviewers find the same minor defect, SKILL.md doesn't say to add it to ISSUE.md only once.
- **Minor:** `review.sh check` says that the last commit was reviewed, also if one of the reviewers failed twice on it.
- **Minor:** no round in ROADMAP.md builds the check that changing the blamed code makes the failing test pass, which PLAN.md asks for in triage. It matters from round T4 on.
- **Minor:** PLAN.md doesn't say where a triage report waits among findings when the weekly limit is full. Findings wait "most serious first", and a triage report has no severity. It matters when the queue is built.
- **Minor:** if a project has GitHub's private reporting off, like BlueWallet, PLAN.md sends private findings by email, but no round in ROADMAP.md builds that. It matters when round 9 automates private reports.
- **Minor:** stage 1 in PLAN.md doesn't mention round T4, its live run for triage, and no document says how many reports T4 may hand over. It matters before T4 starts.
- **Minor:** no round in ROADMAP.md tries "already fixed", "works as intended" and "couldn't reproduce", the second person's check of these answers, or leaving out feature requests. It matters before T4 starts.
- **Minor:** triage can join stage 2, but the maintainer's page, which gets "already fixed", "works as intended" and "couldn't reproduce", is built in stage 3. Until then these answers have to be delivered by hand. It matters before stage 2.
- **Minor:** PLAN.md says to keep Cashu CDK and Bitcoin Keeper private, but every project is public until the private setting is designed. It matters before either project joins.

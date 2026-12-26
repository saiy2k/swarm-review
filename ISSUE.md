# Known issues

## Review notes

- **Minor:** the stage 1 rule in PLAN.md about trying a different model still assumes two verifiers. If a third agent uses the same model as one of the first two, that model gets two of the three votes. It matters when round 4 is built.
- **Minor:** no round in ROADMAP.md builds the check for duplicates, which PLAN.md makes after Reproduce.
- **Minor:** FLOW.md leaves round 7 out for the form check, in the first chart's box, in both tables, and in the sentence about the other rounds.
- **Minor:** in ROADMAP.md, round 7's "It works when" cell has no test for the form check that moves into the server.
- **Minor:** `review.sh find 15 gemini gemini` says that Gemini failed twice, though its answer was saved.
- **Minor:** `review.sh` reads the names of the reviewers as patterns, so it refuses a name like `g.*` only after the models ran.
- **Minor:** the description of the second-opinion skill says that Claude settles findings with the models the user names, but `discuss` only asks the default ones.
- **Minor:** `review.sh` saves answers with mode 644, also if the user's umask is stricter.
- **Minor:** `review.sh discuss` always waits for Fable, so it only works from Claude Code. Its usage text doesn't say so.
- **Minor:** if a signal stops `review.sh`, its temporary folder can stay behind.
- **Minor:** the pipe that takes Fable's answer isn't locked like the saved answers, so another reviewer could read from it while Claude sends the answer.
- **Minor:** if `verdicts.md` has no newline at its end, `review.sh` joins its last row with the first row of `private.md`, so the wrong reviewer can get that row, and `discuss` can miss an open one.
- **Minor:** `review.sh check` creates the review files, and unlocks the answers if it runs during another run.
- **Minor:** if a signal stops `review.sh` where `/bin/sh` is dash, the answers and `private.md` stay locked until its next run.
- **Minor:** if two reviewers find the same minor defect, SKILL.md doesn't say to add it to ISSUE.md only once.

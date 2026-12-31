# Known issues

## Review notes

- **Minor:** in the beta, two reports about the same bug can each get a comment, and nobody approves them first. Each counts towards the project's weekly limit.
- **Minor:** a fix can make the test pass without touching the cause. It can switch the test off, end it early or, with `upstream`, change another dependency, such as the test tool. The runner can't tell, so the agents that try to disprove a finding must read the fix too.
- **Minor:** if a signal stops `review.sh`, its temporary folder can stay behind.
- **Minor:** if a signal stops only `review.sh`, the reviewers it started keep running, and the answers and `private.md` are unlocked while they do.
- **Minor:** the pipe that takes Fable's answer isn't locked like the saved answers, so another reviewer could read from it while Claude sends the answer.
- **Minor:** if a signal stops `review.sh` where `/bin/sh` is dash, the answers and `private.md` stay locked until its next run.
- **Minor:** if two reviewers find the same minor defect, SKILL.md doesn't say to add it to ISSUE.md only once.
- **Minor:** if GitHub's query fails, the last line of `fetch` is the error from `gh`, and not one of the answers in the help. `check` and `reproduce` do the same if Docker fails, except during the format check.
- **Minor:** the replay tests don't compile on Windows, because `tests/replays.rs` uses `std::os::unix` for the test that stops Docker. The program itself isn't affected.
- **Minor:** if a test's command can't be executed, the runner's log doesn't say that the patches were applied, and shows the same exit code, 126, as for a patch that doesn't apply. The line above the code still says which it was.
- **Minor, to decide:** if disprovers disagree about a private finding, SPEC.md says that it goes on marked as disputed. For any other answer, a third disprover decides. Should they decide here too?
- **Minor, to decide:** we don't allow new GitHub accounts with no activity, but nothing says how new is too new, or how much activity is enough.
- **Minor, to decide:** SPEC.md says that a critical private finding waits for the limit for each operator. Should a critical one skip it?

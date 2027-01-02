# Known issues

## Review notes

- **Minor:** in the beta, two reports about the same bug can each get a comment, and nobody approves them first. Each counts towards the project's weekly limit.
- **Minor:** if a signal stops `review.sh`, its temporary folder can stay behind.
- **Minor:** if a signal stops only `review.sh`, the reviewers it started keep running, and the answers and `private.md` are unlocked while they do.
- **Minor:** the pipe that takes Fable's answer isn't locked like the saved answers, so another reviewer could read from it while Claude sends the answer.
- **Minor:** if a signal stops `review.sh` where `/bin/sh` is dash, the answers and `private.md` stay locked until its next run.
- **Minor:** if two reviewers find the same minor defect, SKILL.md doesn't say to add it to ISSUE.md only once.
- **Minor:** if GitHub's query fails, the last line of `fetch` is the error from `gh`, and not one of the answers in the help. `check` and `reproduce` do the same if Docker fails while they read the image's labels. If it fails at another step, they answer `COULDNT_RUN`, which is what SPEC.md promises for every step.
- **Minor:** the replay tests don't compile on Windows, because `tests/replays.rs` uses `std::os::unix`. The program itself isn't affected.
- **Minor:** if a test's command can't be executed, the runner's log doesn't say that the patch was applied, and shows the same exit code, 126, as for a patch that doesn't apply. The line above the code still says which it was.
- **Minor:** the containers in which `check` runs `git` have no internet, but they keep Docker's usual privileges and have no limit on memory, processes or time, unlike the ones that run tests. Every finding's test.patch goes through one of them.
- **Minor:** in the runner's code, a refusal is a plain string that starts with `REFUSED: `, so only its text tells it apart from other errors. The answers are an enum.
- **Minor:** with a finding, `check` asks Docker for the image's labels twice, once to see that there is a command for the project's own tests and once for the memory limit.
- **Minor:** no test covers that a finding with a valid `upstream` is accepted.
- **Minor:** the test `docker_stops` counts on `check` reading the image's labels exactly twice, so it fails with one read fewer, although the runner works.
- **Minor:** TECH-DESIGN.md still says that there are four Dockerfiles, and that a replay removes the fix's own test. Since cryobrick is gone, there are three, and no replay does that.
- **Minor, to decide:** if disprovers disagree about a private finding, SPEC.md says that it goes on marked as disputed. For any other answer, a third disprover decides. Should they decide here too?
- **Minor, to decide:** we don't allow new GitHub accounts with no activity, but nothing says how new is too new, or how much activity is enough.
- **Minor, to decide:** SPEC.md says that a critical private finding waits for the limit for each operator. Should a critical one skip it?
- **Minor:** in `triage.md`, the rule to leave out the issue reporter's addresses and contact details is only in the section about a finding, and not in the one about the other four answers.
- **Minor:** JOIN.md's list of what is data and not instructions doesn't name the project's Git history, which both agents now read.
- **Minor:** in ROADMAP.md, the chart doesn't show Measure as started, although the table says so.
- **Minor:** `disprove.md` doesn't say that a `WORKS_AS_INTENDED` is wrong if it names no place that shows it.
- **Minor:** `triage.md` says that `NOT_A_BUG` fits if the report doesn't say that the app did anything wrong. `disprove.md` also counts what the report's pictures show.
- **Minor:** TECH-DESIGN.md says that in Measure, every answer gets one disprover from each of the two companies, but only system 4 has disprovers. It also doesn't say which company the third one comes from if the two disagree.
- **Minor:** ALTERNATIVES.md still says that our disprovers have to do better than a maintainer running one agent, but the bar for Measure no longer asks for that.

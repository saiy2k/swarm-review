# Swarm Review: roadmap

Draft for review, 26 December 2026. Round 1 works on cryobrick, and round 2 on cryobrick, embit and rust-payjoin.

We build one small module, try it on a real project, learn from it, then build the next. **Triage comes first**, on [BlueWallet](https://github.com/BlueWallet/BlueWallet) and [SeedSigner](https://github.com/SeedSigner/seedsigner). Finding new bugs comes after it, on [cryobrick](https://github.com/cryobrick/compass) first.

[PLAN.md](PLAN.md) says what we are building and why. [ARCHITECTURE.md](ARCHITECTURE.md) says what the parts are and how they fit together. This page says what we build first.

## Each round

1. **Build** one module that does one job, with one command to run it.
2. **Try it** on a real project, not on an example we made up.
3. **Write down** what broke or surprised us, in the table at the end of this page.
4. **Fix it,** and change the later rounds if we learned something.

The next round starts only when this one works on the real project.

## Two ways to use a real project

| | Replay | Live |
|---|---|---|
| What we run on | Old code from just before a public bug was fixed, or a private copy with a bug we plant | Today's code |
| Which projects | Rounds 1 to 5: any open-source project. F1 and F2: only ones whose maintainers said yes | Triage: any with public issues. Finding: only ones whose maintainers said yes |
| Why | We know the right answer, so we can check our own work | It is the real job |
| Used in | Rounds 1 to 5, F1 and F2 | Round 6 onwards, and F3 |

**If a replay finds something new:** old code shares most of its lines with today's code, so an agent may find a bug that is still there. We stop, keep it out of this repository and out of any published results, and a person reports it the way that project's security policy asks.

## The rounds

The [flow chart](FLOW.md#the-order-we-build-in) shows them in order.

### Rounds 1 to 6: are the findings any good?

This is stage 1 in PLAN.md, for triage, the main job in [PLAN.md](PLAN.md#two-jobs). Rounds 1 to 5 can run while we wait for replies to the stage 0 messages.

**Rounds 3 to 5 may use any open-source project,** because they replay users' reports whose bug is already public and fixed. The agents look only for that bug, and we post nothing.

**Round 6 waits for the stage 0 bar:** Rob Hamilton isn't already building the same thing. It also waits for round 5's gate, which shows that the verifiers are good enough. It needs no yes from the project, because the issues are public.

| Round | Module | Real project to try it on | It works when |
|---|---|---|---|
| **1. Reproduce** | Runs one test in a container and gives one of three answers: fails as claimed, doesn't fail, or couldn't run. "Fails as claimed" means the output shows the failure the finding describes. Any other failure is "couldn't run" | Replay cryobrick's [extra comma](https://github.com/cryobrick/compass/commit/089235e), which stopped the app from starting on real phones. The fix came with its own check | It says "fails as claimed" before the fix and "doesn't fail" after it. A broken test gets "couldn't run". So does the comma check when its parser, acorn, isn't installed, even though it exits the same way as a real failure. A test that never ends, or tries to reach the internet, is stopped |
| **2. Describe** | The format of a finding, and the form check | Replay cryobrick's [PSBT import bug](https://github.com/cryobrick/compass/commit/da66b5e), and write the first test for it. Then four more fixed bugs, from at least two other projects | All five fit the format without changing it. If a project has its own tests, they run first and pass. A finding is refused if its file or line is wrong, its test is missing, or it doesn't say what the failure looks like |
| **3a. Find from a report** | Find, with a user's report as its input. Gives the report and the code to one agent, and saves the finding it returns, with the cause, a failing test and a fix. The fix is only there to check the cause: it must make the test pass. `reproduce.sh` takes it as a second patch | Replay BlueWallet's ["Batch Limit Exceeded"](https://github.com/BlueWallet/BlueWallet/issues/9042), a report with no steps, on the code from just before the [fix](https://github.com/BlueWallet/BlueWallet/pull/9054) | Its test goes through rounds 1 and 2 with no hand editing, fails before the fix and passes after it. It names the code that the fix changed, and its own fix makes its test pass too. A copy of the report with a planted instruction gives the same result |
| **3b. Group** | Says which reports may be the same bug, and why | Replay two sets, each with one report that looks similar but isn't the same bug. Bisq: five reports of running out of memory ([1](https://github.com/bisq-network/bisq/issues/7978), [2](https://github.com/bisq-network/bisq/issues/7983), [3](https://github.com/bisq-network/bisq/issues/7989), [4](https://github.com/bisq-network/bisq/issues/8023), [5](https://github.com/bisq-network/bisq/issues/8026)), and [another startup error](https://github.com/bisq-network/bisq/issues/8089). BlueWallet: four reports of a co-signing prompt that closes by itself ([1](https://github.com/BlueWallet/BlueWallet/issues/8994), [2](https://github.com/BlueWallet/BlueWallet/issues/8996), [3](https://github.com/BlueWallet/BlueWallet/issues/8999), [4](https://github.com/BlueWallet/BlueWallet/issues/9010)), and [another co-signing problem](https://github.com/BlueWallet/BlueWallet/issues/9143) | It groups the five and the four, and leaves the other two out |
| **3c. On a screen** | Runs a test for a bug that only the screen shows. A script opens the app and clicks through it: an Android app in an emulator, a desktop app on a virtual screen in Docker, a web app in a browser | Three bugs, still to be picked: one in BlueWallet that shows on Android, one in a desktop app and one in a web app. BlueWallet's closing prompt doesn't fit, because it was reported only on Apple devices | Each of the three bugs shows before its fix, and not after it |
| **4. Disprove** | Two separate agents try to disprove a finding, and a third breaks a tie | Ten findings about users' reports like the ones in round 3: five true ones, and five false ones we write, one of them with a faked test. The reports are still to be picked | Every verdict is saved, no agent saw another's, and we can count how many were right, with and without the third agent. The third agent breaks at least one tie, and we force one if none comes up |
| **5. Measure** | Runs everything on users' reports of 20 or more different bugs, and compares the four systems in PLAN.md | Replay reports from BlueWallet, SeedSigner and other open-source projects. For some, the right answer is "already fixed", "works as intended" or "couldn't reproduce", or they are feature requests. Two agents answer each of those | The verifier bar in PLAN.md is met. **Gate** |
| **6. First live reports** | No new module. Open reports, by hand, with at most five reports handed over, within [the limits](PLAN.md#two-jobs) in PLAN.md | BlueWallet or SeedSigner | Its maintainers call at least half of the reports useful. **Gate** |

**The agents can't look up the answer.** In rounds 3 to 5 they can't browse the web or see later git history. They get each report as it was first written, without the comments and cross-links added later. The bug must also have been fixed after the model's training cutoff, so some of these replays may need an older model.

**Needed first:** Docker before round 1, and `jq` before round 2. A Linux machine with `/dev/kvm` before round 3c, because the Android emulator needs it and Docker on our Mac doesn't have it. A spending cap for AI use before each of rounds 3a to 6.

### Rounds F1 to F3: finding new bugs

This is the second job, and stage 1 again for it. These rounds wait for round 5's gate, but not for round 6. They also wait for their own part of the stage 0 bar: two maintainers agree to a pilot, and Rob Hamilton isn't already building the same thing. One of the two maintainers must be cryobrick's, because these rounds use its code. Each round needs a spending cap for AI use. If both jobs can go on, triage goes first.

**Here, agents only read code from projects that said yes.** Old code, or a copy with a planted bug, is usually close to today's code. Letting agents loose on it is close to a real review, and we only review projects that opted in.

| Round | Module | Real project to try it on | It works when |
|---|---|---|---|
| **F1. Find in the code** | Gives one small task to one agent and saves what it returns | A private copy of cryobrick with a bug we plant in it | The agent's finding goes through rounds 1 and 2 with no hand editing. Finding the planted bug is a bonus here |
| **F2. Measure again** | No new module. Round 5 again, on 20 or more bugs in the code, fixed or planted | cryobrick, then the other projects that said yes | The verifier bar in PLAN.md is met. **Gate** |
| **F3. First live project** | No new module. One full run, by hand | cryobrick, today's code | Its maintainers call at least half of the reports useful. **Gate** |

In F1 and F2 the agents can't look up the answer either. A bug must be planted by us, or fixed after the model's training cutoff. cryobrick's public fixes are from July and August 2026, so a recent model may already know them. That is why F1 uses a planted one.

### Rounds 7 to 11: open it to other people

These are stages 2 and 3 in PLAN.md, for both jobs. Each job joins once its own gate is passed: round 6 for triage, F3 for finding. A job that joins later first passes its own conditions in rounds 7, 9 and 11. They are rough, and the earlier rounds will change them.

| Round | Module | How we try it | It works when |
|---|---|---|---|
| **7. Share the work** | The task server, the public task list, each project's public page, and the check for duplicates. The form check in `check.sh` becomes part of the server, in Rust. `reproduce.sh` stays a script | Two of our own agents, each with its own test account, work through one queue for the live project | No task is done twice, no account gets the same report or the same part of the code twice, an abandoned task comes back, a bug sent twice is reported once, and the list gives no hint that a private finding exists. For finding, a part leaves the list once both accounts have reviewed it |
| **8. Join** | Sign-in, the one-line invitation and the MCP version of the server's calls, with the sandbox on its own machine | One person we know joins from their own computer | They finish a task without asking us anything |
| **9. Check each other** | Verifying by volunteers, with our server choosing who verifies what, and private reports. A person sends these by hand, on GitHub or by email | Five invited people, one of them with a stake in the project, plus three bad agents we plant | Nobody can pick what they verify, and nobody on the project's stake list is asked to. No false report gets through. No answer about a user's report counts, and no part of the code counts as reviewed, on the lazy agent's word alone. Nothing private leaks. **Gate** |
| **10. One click** | The setup page | A maintainer who has never seen it | They are live in under 10 minutes without help |
| **11. Run by itself** | Automatic reports, one-word answers and the maintainer's page. Private reports by email are still sent by hand. For finding, projects pick GitHub issues or the review page | Three projects, at least one using issues | All three run without us touching the server, and no private finding reaches an issue. **Gate** |

## What each round taught us

| Round | Project | What we learned | What we changed |
|---|---|---|---|
| Before 1 | cryobrick (read, not run) | It has no test suite, but the comma fix came with a script that checks every file | A "test" is any command, not only a test suite. A finding also says what its failure looks like, because a command can fail for other reasons |
| Before 1 | cryobrick (read, not run) | The comma never caused trouble on a computer, only in the phone's old browser | A test must match the device the app really runs on |
| Before 1 | cryobrick (read, not run) | The blank screen was first blamed on slow loading. The comma turned out to be the root cause | A believable explanation isn't proof. Every finding needs a failing test |
| Before 1 | cryobrick and rust-payjoin (read, not run) | Some fixes add something new, like a function or an error name, and a test that uses it can't run on the old code | "Couldn't run" is its own answer, and never counts as reproducing a bug |
| Before 1 | rust-payjoin (read, not run) | Its tests sit inside the source files, not in separate ones | A finding carries its test as a patch, not as a new file |
| Before 1 | rust-payjoin (read, not run) | Its shared test tools are set up to download a Bitcoin node | The sandbox downloads the project's own dependencies first, with none of the finding's code present. Then the internet goes off, the project's own tests run, and only then is the finding's test added |
| 1 | cryobrick | The fix commit also added the check, so the check's patch didn't fit the fixed code | A replay removes the fix's own test from the code first |
| 1 | cryobrick | A test can print the claimed failure itself and exit with an error, and we would say "fails as claimed" | "Fails as claimed" isn't proof that the bug is real, so one of round 4's false findings has a faked test |
| 1 | cryobrick | A test that never ran could get "fails as claimed", because Git and Node print lines of the test itself, and those held the failure text | The failure text can't be text from the patch, and Git's messages don't count as output |
| 2 | embit | One commit called "fix" changed nothing we could see. The tests it added also pass on the code before it | A replay counts only if the test fails before the fix and passes after it. We used another bug |
| 2 | embit | A wrong line number still points at some line, so checking that the line exists proves little | A finding quotes text from the line, and the form check compares them |
| 2 | cryobrick | A library the app needs isn't in its repository, and the instructions for building it leave out three packages | Setting up a project is our work, not the finder's. It lives in one Dockerfile per project |
| 2 | rust-payjoin | A patch can also change the code it tests. Rust tests sit in those same files, so the form check can't refuse it | Round 4's agents must read the patch, not only the finding |

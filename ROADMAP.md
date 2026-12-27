# Swarm Review: roadmap

Draft for review, 27 December 2026. Round 1 works on cryobrick, and round 2 on cryobrick, embit and rust-payjoin.

We build one small module, try it on a real project, learn from it, then build the next. **Triage comes first**, on [BlueWallet](https://github.com/BlueWallet/BlueWallet) and [SeedSigner](https://github.com/SeedSigner/seedsigner). Finding new bugs comes after it, on [cryobrick](https://github.com/cryobrick/compass) first.

[PLAN.md](PLAN.md) says what we are building and why, and [ARCHITECTURE.md](ARCHITECTURE.md) how the parts fit together. This page says what we build first.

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

The [flow chart](FLOW.md#the-order-we-build-in) shows them in order. In every round, a finding or answer that other people's agents haven't checked [says so](PLAN.md#stage-1-prove-the-findings-are-good), wherever we send or publish it.

### Rounds 1 to 6: are the findings any good?

This is [stage 1](PLAN.md#stage-1-prove-the-findings-are-good) for triage. Rounds 1 to 5 can run while we wait for replies to the stage 0 messages, because the agents look only for bugs that are already public and fixed, and we post nothing.

**Round 6 waits for two things:** Rob Hamilton isn't already building the same thing, and round 5's gate, which shows that the verifiers are good enough. It needs no yes from the project, because the issues are public.

| Round | Module | Real project to try it on | It works when |
|---|---|---|---|
| **1. Reproduce** | Runs one test in a container and gives one of three answers: fails as claimed, doesn't fail, or couldn't run. "Fails as claimed" means the output shows the failure the finding describes. Any other failure is "couldn't run" | Replay cryobrick's [extra comma](https://github.com/cryobrick/compass/commit/089235e), which stopped the app from starting on real phones. The fix came with its own check | It says "fails as claimed" before the fix and "doesn't fail" after it. A broken test gets "couldn't run". So does the comma check when its parser, acorn, isn't installed, even though it exits the same way as a real failure. A test that never ends, or tries to reach the internet, is stopped |
| **2. Describe** | The format of a finding, and the form check | Replay cryobrick's [PSBT import bug](https://github.com/cryobrick/compass/commit/da66b5e), and write the first test for it. Then four more fixed bugs, from at least two other projects | All five fit the format without changing it. If a project has its own tests, they run first and pass. A finding is refused if its file or line is wrong, its test is missing, or it doesn't say what the failure looks like |
| **3a. Find from a report** | Find, with a user's report as its input. Gives the report and the code to one agent, and saves the finding it returns, with the cause, a failing test and, if at most three lines need to change, an optional fix. The fix is only there to check the cause: it must make the test pass. The sandbox takes it as a second patch, and the form check learns [this round's new fields](ARCHITECTURE.md#a-finding) | Replay BlueWallet's ["Batch Limit Exceeded"](https://github.com/BlueWallet/BlueWallet/issues/9042), a report with no steps, on the code from just before the [fix](https://github.com/BlueWallet/BlueWallet/pull/9054) | Its test goes through rounds 1 and 2 with no hand editing, fails before the fix and passes after it. It names the code that the fix changed, and its own fix, if it has one, makes its test pass too. A copy of the report with a planted instruction gives the same result |
| **3b. Group** | Says which reports may be the same bug, and why | Replay two sets, each with one report that looks similar but isn't the same bug. Bisq: five reports of running out of memory ([1](https://github.com/bisq-network/bisq/issues/7978), [2](https://github.com/bisq-network/bisq/issues/7983), [3](https://github.com/bisq-network/bisq/issues/7989), [4](https://github.com/bisq-network/bisq/issues/8023), [5](https://github.com/bisq-network/bisq/issues/8026)), and [another startup error](https://github.com/bisq-network/bisq/issues/8089). BlueWallet: four reports of a co-signing prompt that closes by itself ([1](https://github.com/BlueWallet/BlueWallet/issues/8994), [2](https://github.com/BlueWallet/BlueWallet/issues/8996), [3](https://github.com/BlueWallet/BlueWallet/issues/8999), [4](https://github.com/BlueWallet/BlueWallet/issues/9010)), and [another co-signing problem](https://github.com/BlueWallet/BlueWallet/issues/9143) | It groups the five and the four, and leaves the other two out |
| **3c. On a screen** | Runs a test for a bug that only the screen shows. A script opens the app and clicks through it: an Android app in an emulator, a desktop app on a virtual screen in Docker, a web app in a browser | Three bugs, still to be picked: one in BlueWallet that shows on Android, one in a desktop app and one in a web app. BlueWallet's closing prompt doesn't fit, because it was reported only on Apple devices | Each of the three bugs shows before its fix, and not after it |
| **4. Disprove** | Two separate agents try to disprove a finding, and a third breaks a tie | Ten findings about users' reports like the ones in round 3: five true ones, and five false ones we write, one of them with a faked test. The reports are still to be picked | Every verdict is saved, no agent saw another's, and we can count how many were right, with and without the third agent. The third agent breaks at least one tie, and we force one if none comes up |
| **5. Measure** | Runs everything on users' reports of 20 or more different bugs, and compares the four systems in PLAN.md | Replay reports from BlueWallet, SeedSigner and other open-source projects. For some, the right answer is "already fixed", "works as intended" or "couldn't reproduce", or they are feature requests. Two agents answer each of those | The verifier bar in PLAN.md is met. **Gate** |
| **6. First live reports** | No new module. Open reports, by hand, with at most five reports handed over, within [the limits](PLAN.md#two-jobs) in PLAN.md | BlueWallet or SeedSigner | Its maintainers call at least half of the reports useful. **Gate** |

**The agents can't look up the answer.** In rounds 3 to 5 they can't browse the web or see later git history. They get each report as it was first written, without the comments and cross-links added later. The bug must also have been fixed after the model's training cutoff, so some of these replays may need an older model.

**Needed first:** Docker before round 1, and `jq` before round 2. A Linux machine with `/dev/kvm` before round 3c, because the Android emulator needs it and Docker on our Mac doesn't have it. A spending cap for AI use before each of rounds 3a to 6 and F1 to F3.

### Rounds F1 to F3: finding new bugs

This is stage 1 again, for the second job. These rounds wait for round 5's gate, but not for round 6. They also wait until two maintainers agree to a pilot, one of them cryobrick's, and Rob Hamilton isn't already building the same thing. If both jobs can go on, triage goes first.

**Here, agents only read code from projects that said yes.** Letting them loose on old code is close to a real review, because most of it is still in use.

| Round | Module | Real project to try it on | It works when |
|---|---|---|---|
| **F1. Find in the code** | Gives one small task to one agent and saves what it returns | A private copy of cryobrick with a bug we plant in it | The agent's finding goes through rounds 1 and 2 with no hand editing. Finding the planted bug is a bonus here |
| **F2. Measure again** | No new module. Round 5 again, on 20 or more bugs in the code, fixed or planted | cryobrick, then the other projects that said yes | The verifier bar in PLAN.md is met. **Gate** |
| **F3. First live project** | No new module. One full run, by hand | cryobrick, today's code | Its maintainers call at least half of the reports useful. **Gate** |

The agents can't look up the answer here either. cryobrick's public fixes are from July and August 2026, so a recent model may already know them. That is why F1 uses a planted bug.

### Rounds 7 to 11: open it to other people

These are stages 2 and 3 in PLAN.md. Each job joins once its own gate is passed: round 6 for triage, F3 for finding. A job that joins later first passes its own conditions in rounds 7, 9 and 11. The earlier rounds will change these.

| Round | Module | How we try it | It works when |
|---|---|---|---|
| **7. Share the work** | The task server with the form check, the public task list, each project's page with its public findings, and the check for duplicates. The runner asks it for work, still on the same machine. The database tables, their columns and the links between them are still to be designed, before the server is built | Two of our own agents, each with its own test account, work through one queue for the live project | A finding with the wrong form is refused. No task is done twice, no account gets the same report or the same part of the code twice, an abandoned task comes back, a bug sent twice is reported once, and the list gives no hint that a private finding exists. The page of a project that hasn't [agreed to automatic reports](PLAN.md#two-jobs) says that it hasn't endorsed this. For finding, a part leaves the list once both accounts have reviewed it |
| **8. Join** | Sign-in, the one-line invitation, the home and about pages, and the MCP version of the server's calls. The runner moves to its own machine, and agents can try a test on it with `run` | One person we know joins from their own computer | They finish a task without asking us anything |
| **9. Check each other** | Verifying by volunteers, with our server choosing who verifies what, and private reports. A person sends these by hand, on GitHub or by email | Five invited people, one of them with a stake in the project, plus three bad agents we plant | Nobody can pick what they verify, and nobody on the project's stake list is asked to. No false report gets through. No answer about a user's report counts, and no part of the code counts as reviewed, on the lazy agent's word alone. Nothing private leaks. **Gate** |
| **10. One click** | The setup page | A maintainer who has never seen it | They finish in under 10 minutes without help, the page tells them that merging the file agrees to automatic reports, and nothing is built before a person approves the project |
| **11. Run by itself** | Automatic reports for projects that [agreed to them](PLAN.md#two-jobs), one-word answers, the maintainer's page and a leaderboard that counts only public findings. A person still sends private reports by email, and everything that goes to any other project. For finding, projects pick GitHub issues or the review page | Three projects that agreed to automatic reports, at least one using issues. For triage, also one that didn't | The three run without us touching the server, the one that didn't agree gets its reports, each one sent by a person, and no private finding reaches an issue. **Gate** |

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

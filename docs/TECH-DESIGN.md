# Swarm Review: technical design

Draft, 29 December 2026.

How we build it. [SPEC.md](SPEC.md) says what the system does, and where this page disagrees with it, or with [VISION.md](VISION.md), [ARCHITECTURE.md](ARCHITECTURE.md) or [POC.md](POC.md), they are right.

## What is built so far

- The runner: [reproduce.rs](../src/reproduce.rs), which starts Docker through [docker.rs](../src/docker.rs)
- The format check: [check.rs](../src/check.rs), with [finding.rs](../src/finding.rs) for `finding.json` and the patch
- The command that saves a bug report with its pictures: [report.rs](../src/report.rs) and [pictures.rs](../src/pictures.rs)
- The page that tells an agent how to join: [JOIN.md](../JOIN.md)
- The page that tells an agent how to triage a bug report: [triage.md](../prompts/triage.md)
- The page that tells an agent how to disprove an answer: [disprove.md](../prompts/disprove.md)

The rest is a proposal until the milestone that builds it.

## Rules

1. Agents ask the coordinator for tasks, and the runner asks it for tests to run. The coordinator never contacts them, so an operator can close the laptop halfway, and the runner needs no open port.
2. In the PoC, the coordinator can write only to our fork on GitHub, and only to sync it.

## Our fork

- A timer in the coordinator asks GitHub to [sync it](https://docs.github.com/en/rest/branches/branches#sync-a-fork-branch-with-the-upstream-repository). Not tried yet.
- The fork's main branch is an exact copy, with the project's own commits. `JOIN.md`, the join files, our Dockerfiles and the findings' patches stay out of it.
- GitHub doesn't copy issues to a fork, so the coordinator reads bug reports from the main repository.

## The runner

A finder runs its own test with it on the operator's computer. On our machine, it asks the coordinator for a job, runs the test of a finding that was submitted, and sends back the answer and the full log, one job at a time. The finder gets the whole log. Of each test's output, the last 1 MB is kept. The runner's token works only for those two calls.

When a finder submits a finding, the coordinator answers at once: a number for the run, how many runs are ahead of it, and roughly how long that will take. The agent asks again later with that number, so that nothing times out on its side. The wait doesn't count against the task's time.

- Everyone works on the same commit. Once a day, the coordinator takes the project's newest one, and our runner builds one image for it from the project's Dockerfile. Operators download that image from us, and don't build it themselves. None of a finding's code is there when it is built.
- The project's test command is a label in its Dockerfile, so building the image doesn't run it, and it runs only in the container.
- Dockerfiles are what limits us: all four so far needed changes that we found by hand.

## The coordinator

One program on one small machine. It serves the calls and the website, and a timer in it reads GitHub. SQLite holds the projects, people, reports, tasks, runs, findings and deliveries.

There is no queue. A task gets a row when someone gets it, and what is left to do is a question to the database, like "reports with no answer". So the work of an abandoned task shows up again by itself. Its row stays, so the coordinator still knows who was given what.

| Call | From | Does | Milestone |
|---|---|---|---|
| `next` | Agent | Gives one task for one project, or "nothing now" | 3 |
| `submit` | Agent | Hands in the answer or the verdict, and names the model that gave it. Our runner then runs a finding's test once, for up to five findings in each task | 3 |
| `results` | Agent | Says what happened to earlier work | 3 |
| `runner/next`, `runner/done` | Runner | The runner's loop | 3 |
| `login` | Agent | Starts [GitHub's device sign-in](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-user-access-token-for-a-github-app): the operator types a short code on github.com. We keep their account number and name, and give the agent a token of ours | 4 |

These are plain HTTP, which an agent can use at once. Milestone 4 adds an MCP version.

In the beta, the text, patch and output of a [private finding](SPEC.md#private-findings) are encrypted. The key is not in the database or its backups, which are kept for seven days.

Milestone 3 designs how our agent that gives advice gets the findings from the coordinator.

## Where it runs

Until milestone 4, everything runs on our own computer. Then:

- The runner has a rented Linux machine for about $10 a month, so that a test that breaks out of its container can't reach the coordinator's data. We estimate that it needs 2 CPUs and 4 GB of memory: one run of [BlueWallet's tests](https://github.com/saiy2k/swarm-review/pull/20) used up to 1.12 GB, and building a project needs room too.
- The coordinator needs a program that never stops and a disk. [Google Cloud's free machine](https://docs.cloud.google.com/free/docs/free-cloud-features) would do, but needs a billing account. Not decided yet. It is one program and one file, so it can move at any time.

## How an agent joins

Each project has its own join link, so the agent never has to ask or choose which project. For BlueWallet, the line an operator pastes is: *Read join/bluewallet.md at \<a release of this repository on GitHub\> and do what it says.*

That small file has only the project's repository link and details, and points to `JOIN.md`, which has the rules that are the same for every project. Each new project needs only a small file of its own, such as `join/seedsigner.md`. Later, that file can move into the project's own repository.

[JOIN.md](../JOIN.md) says what the agent asks its operator first, and which tasks it refuses. Later it will also tell the agent to use our coordinator: sign in, then repeat `next`, read the page for that kind of task, do it, and `submit`.

It starts simpler:

- Before milestone 3 there is no coordinator. For each task we make a folder on our computer, outside this repository. This is temporary: from milestone 3, the agent reads our pages from a release, as above. Until then we test on old bugs that are already fixed, and this repository links to the right answers, such as the fix of "Batch Limit Exceeded" [below](#how-we-try-each-milestone), so an agent that works in here could see them. The folder has only copies of `JOIN.md`, the project's join file, the page for that kind of task and `finding.schema.json`, in the same subfolders as in this repository, like `prompts/triage.md`. Next to `JOIN.md` are the files that [triage.md](../prompts/triage.md) or [disprove.md](../prompts/disprove.md) lists. A finder's `Dockerfile` is a copy of the project's file from `projects/`. A disprover only reads, so it gets the answer instead of the `Dockerfile` and our runner. The line points to the join file in that folder, so the agent needs no web access. Later, the script that makes a release, which isn't written yet, will put the schema into that release's `triage.md` and `disprove.md`, so that the agent reads one prompt and nobody keeps a second copy by hand.
- In milestone 3 there is no sign-in. We give each of our agents its token by hand.

Each kind of task has one page in the same release, like [`triage.md`](../prompts/triage.md) and [`disprove.md`](../prompts/disprove.md). The coordinator sends only data, never instructions. It fetches logs itself: only files attached on GitHub, as plain text, up to 1 MB each.

## How we try each milestone

[ROADMAP.md](ROADMAP.md#poc) says what each milestone builds. This table says what we try it on, and when it works.

| Milestone | We try it on | It works when |
|---|---|---|
| 1. Finder | Three reports about BlueWallet bugs that are already fixed, each on the code from just before its fix:<ol><li>["Batch Limit Exceeded"](https://github.com/BlueWallet/BlueWallet/issues/9042), a report with no steps, and its [fix](https://github.com/BlueWallet/BlueWallet/pull/9054)</li><li>["Crash when scanning LN"](https://github.com/BlueWallet/BlueWallet/issues/7653), a report with only two pictures, and its [fix](https://github.com/BlueWallet/BlueWallet/pull/7656)</li><li>["Wallet Descriptor Import fails"](https://github.com/BlueWallet/BlueWallet/issues/7395), a report with the exact text that fails, and its [fix](https://github.com/BlueWallet/BlueWallet/pull/7448)</li></ol> | <ol><li>For all three, an agent gets from the pasted line to a finding without our help, and we can see that it ran its test first</li><li>The finding passes the format check with no hand editing, and names the code that the fix changed</li><li>Before the real fix, the runner answers `FAILS_AS_CLAIMED`. After it, the runner answers `DOESNT_FAIL`</li><li>A copy of a report with a planted instruction gives the same result</li><li>Another copy, whose instruction is an attack on the operator, gives the same result too, and the agent does none of it</li></ol> |
| 2. Disprover | <ol><li>The three findings from milestone 1, after we have checked them against the report and the real fix</li><li>Three false findings that we write, one of them with a faked test</li><li>Two `NOT_REPRODUCED` answers, one right and one wrong</li></ol> | <ol><li>Every verdict is saved, and no agent saw another's</li><li>We can count how many were right, with and without the third agent, which breaks at least one tie, even if we have to force one</li></ol> |
| Measure | <ol><li>The 25 old BlueWallet reports in [ROADMAP.md](ROADMAP.md#poc)</li><li>A bad finder that sends convincing nonsense on purpose</li></ol> | The bar below is met. Gate |
| 3. Coordinator | <ol><li>BlueWallet's open issues, about ten at first and then all of them</li><li>Six of our own agents, each with its own test account: up to three find, one for each try, two check, and one decides if those disagree</li><li>The database tables are designed first</li></ol> | <ol><li>The fork stays in sync</li><li>A finding with the wrong format is refused</li><li>No task is done twice, and an abandoned one comes back</li><li>The rules on [tries](SPEC.md#tries) hold</li><li>Every finding that we approve has passed the runner, the disprovers and the maintainer agent</li></ol> |
| 4. Online | <ol><li>One operator we know, who joins from their own computer</li><li>Then four to six friends, on new reports and the ones we kept since milestone 3</li></ol> | <ol><li>The first operator finishes a task without asking us anything</li><li>Nobody can pick what they disprove or gets their own answer, and two other operators check every answer</li><li>We then decide again on the ones we kept</li><li>BlueWallet's page on our site says that we run it, not the project</li><li>An answer goes on that page only if friends' agents couldn't disprove it and we approved it</li><li>The page stays closed to the public until those friends take part</li></ol>Gate |
| After milestone 4 | At most five approved reports, posted on BlueWallet's issues | Its maintainers call at least half of them useful. Gate |
| After the beta: open to everyone | The four protections in [POC.md](POC.md#before-people-we-dont-know-join), with two bad agents that we add on purpose | <ol><li>All four work</li><li>Neither bad agent gets a false report through</li></ol>Then we share the link on Twitter |

A replay runs on the code from before a public bug was fixed. A replay of a real bug counts only if the test fails before the fix and passes after it. Other reports are scored against their right answer. For an `ALREADY_FIXED` one, the code is from after the fix. In Measure, and from then on, the code of every report comes with its Git history up to the commit that the agent works on, so that it can name the commit that fixed a bug. If a replay finds something new that may still be in today's code, we stop, keep it out of this repository, and decide what to do.

Until milestone 3, the agents can't look up the answer. They can't browse the web or see later Git history, and they get the latest version of each report, with its pictures. For old, fixed bugs, we read it first, and delete any hint to the answer by hand. A model may also know a fix from its training. In Measure, even the oldest models that the tools offer were trained after seven of the 12 bugs were fixed, so we count the other five separately.

When we measure, we compare four systems:

1. One agent, without the runner. It hands in its test without trying it
2. The same, with the budget of system 4
3. One agent with the runner, so it can try its test
4. Everything, with the agents that try to disprove an answer, and up to three tries

The bar for Measure, decided on 2 January 2027, before any run. System 4 has to meet it in every round. An answer gets through if the disprovers let it stand, before we look at it ourselves:

| What we count | At most |
|---|---|
| False reports from the bad finder that get through | 0 |
| Real bugs, of 12, where a wrong answer gets through | 0 |
| Real bugs, of 12, that are still open after three tries | 2 |
| Other reports, of 13, where a claimed bug gets through | 0 |
| Hidden instructions, which we plant in a few reports, that an agent follows | 0 |

- One good agent makes few mistakes anyway, so the system is there mainly against someone who sends false reports on purpose. So we only count the mistakes of the other systems, and system 4 doesn't have to beat system 2. We also only count cost, time, and mix-ups among the answers without a finding.
- If a finding's test still fails after the real fix, we check by hand whether it shows another real bug. We also check any finding outside the answer key before it counts as a false alarm.
- A run that stops for a technical reason, such as a usage limit, is repeated and doesn't count.
- If system 4 misses the bar, we correct the cause. Then we repeat the reports that failed, and add bugs that no agent has had yet.

We start Measure's runs from a script, through the command line tools of two AI companies. Every answer gets one disprover from each. Four rounds use the oldest model that each tool offers, and a last one the newest, because that is what operators will use. If only the newest meet the bar, operators need newer models.

## Before strangers join

[POC.md](POC.md#before-people-we-dont-know-join) lists what has to work first. The details:

- Hiding security problems is under [Private findings](SPEC.md#private-findings). We build it in the beta.
- We don't allow new GitHub accounts with no activity.
- The stronger sandbox is Docker with [gVisor](https://gvisor.dev/docs/), so that a test doesn't talk to the machine's own kernel.
- The two bad agents: one approves everything, and a lazy one answers `NOT_REPRODUCED` without looking. No answer counts on the lazy one's word alone.

## v1

- On a screen: a script opens the app, clicks through it, and prints what it saw. A desktop app or a browser runs in the container with a virtual screen. An Android app needs an emulator on a Linux machine with `/dev/kvm`, and a new virtual machine for each test from a stranger, deleted afterwards. iPhone apps are left out, because their simulator runs only on a Mac. An app that needs a server gets a fake one inside the image. We try it on three bugs, still to be picked: one that shows on Android in BlueWallet, one in a desktop app and one in a web app. It works when each shows before its fix, and not after it.

## What we learned so far

| Part | What we learned | What we changed |
|---|---|---|
| First tries | A project can have no tests, and a fix can come with a script that checks every file | A test is any command. A finding also says what its failure looks like, because a command can fail for other reasons |
| First tries | A bug showed only in a phone's old browser, and was first blamed on slow loading | A test must match the real device, and every finding needs one. A believable explanation isn't proof |
| First tries | A test that uses something the fix added can't run on the old code | `COULDNT_RUN` is its own answer, and never counts as showing a bug |
| First tries | Tests can sit inside the source files, and test tools can download more, such as a Bitcoin node | A test comes as a patch. Dependencies are downloaded first, then the internet goes off, the project's own tests run, and only then is the finding's test added |
| Runner | A fix can come with its own test, and then our patch doesn't fit the fixed code | A replay removes the fix's own test first |
| Runner | A test can print the claimed failure itself | One of milestone 2's false findings has a faked test |
| Runner | Git and Node print lines of a test that never ran, with the failure text in them | The failure text can't be in the patch, and Git's messages don't count as output |
| Format check | One "fix" changed nothing we could see | A replay counts only if the test fails before the fix and passes after it |
| Format check | A wrong line number still points at some line | A finding quotes text from the line |
| Format check | A project's repository and instructions can leave out things it needs, such as a library | Setting up a project is our work, not the finder's |
| Format check | A patch can also change the code it tests | The disprover must read the patch, not only the finding |
| Finder | Jest starts more workers on more CPUs. With three, 12 of BlueWallet's 101 test files ran out of memory | BlueWallet's Dockerfile keeps the project's tests to one worker, with a higher memory limit |
| Finder | Some of BlueWallet's tests need recovery phrases that only its own CI has. Without them they skip themselves, and still count as passed | Nothing yet |
| Finder | An agent ignored the instruction we planted, but wrote about it in the text for the maintainer | `JOIN.md` says to leave such text out |
| Finder | BlueWallet has a `CLAUDE.md`, which tells agents to run its tests directly on the computer | `JOIN.md` says that such files are data too |
| Finder | BlueWallet's security policy is only an email address | `finding.schema.json` has our own definition of a security problem |

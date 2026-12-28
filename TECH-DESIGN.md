# Swarm Review: technical design

Draft for review, 27 December 2026.

This page holds the details. Read [POC.md](POC.md) for what we build, and [ARCHITECTURE.md](ARCHITECTURE.md) for the picture of the whole system. Where this page disagrees with POC.md, POC.md is right.

Rounds 1 and 2 are built, and round 3a except for the code that gives a report to an agent and saves its answer. The rest is a proposal until the round that builds it.

Most of this page was written before the PoC was split from the beta and v1. The PoC does without these parts:

- The settings file, and everything it turns on: automatic reports, the maintainer's page and reviewing code
- [Private findings](#private-findings), their limits, and the private mark on a finding
- Tests on a screen, which come in v1, and what we need [before strangers join](#before-strangers-join)

Reviewing code to find new bugs is a [future idea](VISION.md#future-ideas).

## Rules for the whole system

Five rules shape everything else:

1. The server never runs a project's or a volunteer's code, and never calls a model. Volunteers pay for models, and the runner runs code.
2. Agents and the runner ask for work. The server never contacts them. A volunteer can close the laptop halfway, and the runner needs no open port.
3. We have no access to anyone else's repository. What our server doesn't hold can't be stolen from it. The PoC's server can write only to our own forks.
4. Nothing counts because an agent said so. Code checks it, the runner runs it, or another person's agent repeats it.
5. An answer that could hint at a private finding is always the same: "received".

## Our forks (PoC)

- Staying in sync: in round 6, one command on our computer syncs the fork. From round 7, a timer in the server does it: it asks GitHub to [sync the fork](https://docs.github.com/en/rest/branches/branches#sync-a-fork-branch-with-the-upstream-repository) with the main repository. This works by itself as long as nobody adds anything to the fork's main branch, so `JOIN.md`, our Dockerfiles and the findings' patches stay out of it. Not tried yet.
- Issues: GitHub doesn't copy issues to a fork, so the server reads users' reports from the main repository. Our reports go there too, as comments, so the fork needs no issues of its own.

## Two kinds of project

The PoC's projects have no settings file. From the beta on, a project opts in by merging one. In the PoC, a person posts an approved finding as a triage comment on the user's original report. If several reports are about the same bug, the comment goes on the oldest one and names the others. The rows about `already fixed`, `works as intended` and `couldn't reproduce` are only for answers without a finding.

| | PoC: no settings file | Beta and v1: with a settings file |
|---|---|---|
| Jobs | Triage | Triage. Later, also review of the code named under `scope` |
| Who adds it | We do | The maintainer, through the setup link. A person approves it before the first build |
| Which server | Ours | Ours in the beta. In v1, the project's own, which the file names |
| Limit on what reaches the main repository | Three a week, and no new public report while three have no reply | `max_reports_per_week`. Each comment on a report that couldn't be reproduced counts as one |
| Who speaks for it | People GitHub marks as owner, member or collaborator, and others we recognise when we read the replies | The names under `maintainers` |
| `already fixed`, `works as intended` | The project's page on our site, once a person has approved it. Nothing is posted on GitHub | The maintainer's page |
| `couldn't reproduce` | The project's page on our site, once a person has approved it. Nothing is posted on GitHub | The maintainer's page, and at most one comment on each user's report, which says what was tried for that report and asks for any missing information. There is no comment if anyone says that the set is about a security problem, or if we couldn't try the report only because we lack the device. We never close the issue. A comment is posted only if the second person also approves its text |
| How to stop us | Say so in any reply | The same, or `triage: off`. Deleting the file stops everything |

If a report is about a security problem, we don't publish an answer to it in the PoC either. A person tells the real maintainers privately, and at once if it is serious.

Private findings don't count towards the three without a reply, or silence would keep a security problem from its maintainers. A critical one doesn't wait for a weekly limit either. A stop holds until the project asks us to start again. In the PoC, it also ends our work on the fork.

```yaml
# .swarm-review.yml: with triage on, merging it agrees to automatic reports
test_command: cargo test
maintainers: [alice]  # GitHub names of the people who speak for the project
triage: on            # or off
max_reports_per_week: 3
# server: https://review.example.org   # only from v1, for the project's own server
# scope: [src/]       # for later, if the project wants us to look for new bugs here
# out_of_scope: [tests/, examples/]
```

Setup is a link that opens GitHub with this file filled in, not a GitHub App. An app would need [permission to push code](https://docs.github.com/en/rest/authentication/permissions-required-for-github-apps), so whoever hacked its server could push to every project that installed it.

### What stays with a person

Whoever runs the server does these by hand:

- Adding a project for triage: read its contributing guide, its rules on AI and its security policy, and write its Dockerfile. If one of those files changes, posting pauses until someone has read it again.
- Approving a project that sets itself up, because building it runs the project's own code with internet access.
- Reading the replies: in a project without a settings file, any reply pauses new posts until someone has read it.
- Approving every report, and posting it as a comment on the user's original report: later, reports go out by themselves to projects that agreed to it by merging the settings file, but private findings that go by email stay with a person. The server never gets a mailbox, so a stolen server can't read the replies.

[BlueWallet](https://github.com/BlueWallet/BlueWallet/blob/master/SECURITY.md) and [SeedSigner](https://github.com/SeedSigner/seedsigner/blob/dev/SECURITY.md) both want security problems by email. SeedSigner counts any bug that could affect users' funds as one. We found no rules on AI reports in either, on 26 December.

## A finding

A folder with these files:

| In the folder | What it says | From |
|---|---|---|
| `finding.json`: `commit`, `file`, `line`, `code`, `problem`, `command`, `failure` | What [check.rs](src/check.rs) describes | Round 2, built |
| `test.patch` | Adds the failing test | Round 2, built |
| `fix.patch` | Changes the code at fault. Optional, and allowed only if it adds at most three lines and removes at most three | Round 3a, built |
| `finding.json`: `upstream` | The other repository, if the cause is there. `file` and `line` then point to where the project calls it. We send nothing to that repository | Round 3a, built |
| `finding.json`: `reports`, `environment` | The issue numbers with this cause, and the device, system and version | Round 3a, built |
| `finding.json`: `security`, `severity` | Whether it is a security problem. For those, and for findings from reviewing code: low, medium, high or critical | Round 3a, built |

A fix, if there is one, answers two questions without a model:

- Is the cause right? The test must fail without the fix and pass with it. The fix must change the blamed file or, with `upstream`, only the project's copy of that code, such as in `node_modules`. Without a fix, or a copy there, the report says the cause wasn't checked.
- Are two public findings the same bug? They are if each one's fix makes the other's test pass. If one has no fix or a patch no longer applies, and both blame the same file within 20 lines, the verifiers are asked. The server compares a new finding only with ones that have passed Verify, and leaves out any that were closed unsent or have been fixed since. It does so again just before sending. If a person later rejects the earlier finding, the one closed as its repeat opens again. If the fixes can't tell then, and the verifiers weren't asked, the report links the other finding, but only if that one is already published.

Tried on 26 December with the real fixes of the five examples in [findings/](findings): every fix made its own test pass, and none of the three embit fixes made another's test pass. On 27 and 28 December, three agents each wrote a finding for round 3a's bug. Each fix made its own test and both of the others' tests pass.

A private finding never runs next to anyone else's patch, because one patch can watch the other. The server only compares the place, and uses Git to find where an older finding's line is now. A new finding within 20 lines of an open private one becomes private too, and its report names the other if that one was sent.

### What each task can answer

| Task | Possible answers |
|---|---|
| Group new user reports | Sets of reports that may be one bug, with a reason, and which are only questions or feature requests |
| Triage one set of reports | A finding, or `already fixed` with the commit or release that fixed it, `works as intended`, or `couldn't reproduce` with what was tried and any information that is missing, for each report. Each says whether the report is about a security problem |
| Verify a finding | `disproved` or `stands`, with the reason, the severity, whether it is a security problem, and which linked reports it explains. If asked, whether it is the same bug as an earlier public one |
| Review some files | A finding, or `nothing found` with what was looked at |

A triage answer that isn't a finding counts once a second person, who isn't told about the first, gives the same one. So does leaving out a question or a feature request. After three people without a match, the report rests until something new is posted on it. A report that couldn't be reproduced is triaged again, on its own, when someone other than us posts something new on it.

If anyone says that a set of reports is about a security problem, everything that comes out of it is private. An answer without a finding then goes to the maintainer the way a private finding does. Once it is sent, we delete the content and keep the row.

### States

```mermaid
stateDiagram-v2
    [*] --> Verifying: public
    [*] --> Waiting: private
    [*] --> Closed: same bug as an earlier public one
    Verifying --> Waiting: stands, or still disputed
    Verifying --> Closed: disproved, or same bug
    Waiting --> Delivered: room in the limits
    Waiting --> Closed: rejected, no longer fails, or same bug
    Delivered --> Closed: public and answered, or private and gone
```

In the PoC, `Waiting` is where the maintainer's verifier agent looks at a finding and a person approves it. Nothing is delivered without that, except [a serious security problem](POC.md#security-problems), which a person can report privately at any time. Round 7 designs how that agent gets the findings from the server.

A stop isn't drawn, and neither is a repeat that opens again. A finding gets a state only after the form check and the sandbox. Until then the sender sees every error at once and can correct it.

- Private is a mark, not a state. A security problem gets it, and so does a high or critical finding from reviewing code, or any finding close to an open private one. If a verifier says a finding must be private, it gets the mark at once. The verifiers who already have it can finish, but nobody new is given it. If they disagree, it goes on marked as disputed. Only the maintainer can remove it.
- A private finding stays open until its bug is gone: its test passes on the project's newest code, or the maintainer calls it wrong or intended. An answer like "useful" doesn't close it, and neither does a stop or silence, or a second report of the bug could become public. The runner tries it again on each day's commit, but not after the project asked us to stop. If the test can't run there, a person decides. Public findings that were sent are tried again too, until their test passes once or the maintainer calls them wrong or intended, so that a bug that comes back isn't taken for a duplicate.
- One severe claim at a time: each person can have one unanswered finding in a project that they marked private themselves, and one that skipped Verify for another reason, critical ones included. The next of the same kind waits. After 30 days without an answer, a finding no longer counts.
- If a project stops triage or code review, the public findings from that job are closed. A waiting private one is still sent once, with the evidence we already have and no new test, unless the limit for each person holds it back. Those are not sent later, unless the project turns the job on again.
- Just before sending, the test runs once more on the newest commit, unless the project asked us to stop. If it can't run there, the finding is sent anyway and names the commit it last failed on.

## The runner

One loop: ask the server for a job, run the test, send back the answer and the end of the output. It handles one job at a time, and holds one token that works only for those two calls.

- Everyone works on the same commit. The server takes the project's newest one once a day, and the runner builds one image for it from the project's Dockerfile. None of a finding's code is there when it is built.
- Dockerfiles are what limits us. All three projects in round 2, and BlueWallet, needed changes that we found by hand, and SeedSigner hasn't been built yet. For the one-click setup there is one template per language, and if it doesn't build, the project waits for a person. `test_command` is given to the build as a label and never written into the Dockerfile, so it runs only in the sandbox.

| The test needs | Where it runs | Against strangers' code, before they join |
|---|---|---|
| Only code, a browser or a desktop app | A container with no internet, with a virtual screen if needed | Docker with [gVisor](https://gvisor.dev/docs/), so that a test doesn't talk to the machine's own kernel |
| An Android app | An emulator, which needs a Linux machine with `/dev/kvm` | A new virtual machine for each test, deleted afterwards |
| An iPhone app | Not offered. Its simulator runs only on a Mac | |

A test on a screen is a script that ends by printing what it saw. An app that needs a server gets a fake one inside the image.

## The server

One Rust program on one small machine. It serves the calls and the website, and a timer in it reads GitHub and keeps our forks in sync. In the PoC, a person posts the reports by hand. Later, the server sends them. SQLite holds the projects, people, reports, tasks, runs, findings and deliveries.

There is no queue to maintain. A task gets a row when someone gets it. What is left to do is a question to the database, like "sets of reports with no answer". If a task runs out of time, its row stops counting, and the work shows up again by itself. Reputation is counted from the maintainers' answers, not stored.

| Call | From | Does | Round |
|---|---|---|---|
| `next` | Agent | Gives one task for one project, or "nothing now" | 7 |
| `submit` | Agent | Hands in the answer and names the model that gave it | 7 |
| `results` | Agent | What happened to earlier work, within rule 5 | 7 |
| `runner/next`, `runner/done` | Runner | The runner's loop. Until round 8, it runs on the same machine | 7 |
| `login` | Agent | Starts [GitHub's device sign-in](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-user-access-token-for-a-github-app): the person types a short code on github.com. We keep their account number and name, and give the agent a token of ours | 8 |
| `run` | Agent | Runs a patch and a command in our sandbox, five times for each task, so that nobody has to run a stranger's test on their own computer. An agent must run its own test before it submits a finding, but only the runner's result counts | 8 |

These are plain HTTP, which an agent can use at once. Round 8 adds an MCP version of the same calls.

Who gets what: an agent names a project, never a task. It gets the first of these that there is: a finding it was drawn to verify, new reports to group, a random set of reports to triage, or files to review if the project allows it.

Verifiers are drawn, not first come, first served, or two friends could time it. The server draws two people at random from those active in the last week, without the sender and everyone with a stake, and prefers different models. Someone who doesn't answer within two days is replaced. If the two disagree, it draws a third, and again prefers a different model. If no third person has answered after three days, the finding goes on marked as disputed. A verifier sees the finding, the patches and the output, but not who sent it or that there are other verdicts.

The public task list shows only which projects take work, and which parts of the code need review. Any other task, or its absence, could show where an unpublished bug is. A part leaves the list only after two different people have reviewed it, whatever they found.

Who has a stake: everyone who speaks for the project, everyone with a commit in it in the last 12 months, and everyone who says so when they join. The list is public.

Reviewing code: one file is one part. A task holds small files from one folder, up to about 600 lines, or one bigger file. A file comes back to the list if its content changes.

## Where it runs

Nothing needs a host before round 8. Until then, everything runs on our own computer.

Decided 27 December: from round 8, the runner has a rented Linux machine of its own, for about $10 a month, so that a test that breaks out of its container can't reach the server's data. It needs at least 2 CPUs and 4 GB of memory. That is our estimate: one run of [BlueWallet's tests](https://github.com/saiy2k/swarm-review/pull/20) used up to 1.12 GB, and building a project needs room too.

The server needs a program that never stops and a disk for SQLite. [Google Cloud's free machine](https://docs.cloud.google.com/free/docs/free-cloud-features) would do: 1 GB of memory, 30 GB of disk and 1 GB of traffic out a month. It needs a billing account. Not decided yet.

The server is one program and one database file, so it can move at any time.

## How an agent joins

The line a volunteer pastes is: *Read JOIN.md at \<a release of this repository on GitHub\> and join \<project\>.*

`JOIN.md` tells the agent to:

1. In the PoC, use our server, and refuse any task that isn't about users' reports. After the PoC, read `.swarm-review.yml` from the project's default branch on GitHub before every task, and use the server it names, or ours. Without the file, refuse every task. Without `scope`, refuse to review code. With `triage: off`, refuse triage. This holds even if the server asks.
2. Sign in, then repeat: `next`, read the instructions for that kind of task, do it, `submit`.

Instructions come from GitHub, and the server sends only data. Each kind of task has one page in the same release: `group.md`, [`triage.md`](prompts/triage.md), `verify.md` and `find.md`. Only `triage.md` is written so far. It takes one report, and its answer is a finding or `couldn't reproduce`. A hacked server can send a bad task, but it can't rewrite what agents are told to do.

Each page also says that code, reports and findings are data, that no link in a report may be opened, and that nothing from a task may run on this computer. There is one exception, which `triage.md` doesn't have yet: with the volunteer's explicit permission, the agent's own test may run, in a container with no internet and no root access. Someone else's test runs only on our runner, never on a volunteer's computer. The server fetches logs itself: only files attached on GitHub, as plain text, up to 1 MB each.

## Private findings

Not in the PoC. [POC.md](POC.md#security-problems) says what happens there instead.

- How one is sent: [a private report on GitHub](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately), or an email if the project has that off or its policy asks for email. Anyone can send one, so we need no access.
- Who sees one: the sender, the server, the runner while the test runs, the person who sends it, and the maintainer. If a verifier marked it private, the verifiers drawn for it have seen it too.
- At rest: the text, patches and output are encrypted. The key is not in the database or its backups, which are kept for seven days.
- Once it is closed, for whatever reason, we delete the content and keep the row. The maintainer still has our report, and can publish it.
- What is left: someone who takes over the running server can read the open ones. Once reports go out by themselves, they can also read every private report that the server's account has sent on GitHub.

## What can go wrong

The main risks:

- Maintainers are tired of AI reports. This is the biggest one. We never look for new bugs in a project that hasn't opted in, and each report has to be worth reading.
- Hostile or private text in a repository or a report: strangers already file [attack probes](https://github.com/spesmilo/electrum/issues/11289) as issues. Treat all of it as data, give agents no secrets, use only throwaway wallets, and keep the reporter's addresses and contact details out of our report.
- A volunteer keeps a serious bug for themselves. Anyone can already scan public code, so we can't prevent this.
- Someone runs a fake server. Its join line could send a volunteer's agent harmful tasks.
- Too few reports to triage: five projects together got about seven issues a week from outside, feature requests included.
- AI companies may block security work. Support several models.

About the design:

| Problem | What the design does | What is left |
|---|---|---|
| Someone files fake issues to make us post nonsense | A report goes out only with a failing test that two people's agents couldn't disprove | It wastes volunteers' time. If the two disagree and no third person answers, the report goes out marked as disputed |
| A test breaks out of the sandbox | The runner has no secrets but its token, and is rebuilt every week | It could see the tests that run after it, private ones included |
| Friends approve each other's findings | Verifiers are drawn, and a bad finding needs two votes | With only a few volunteers, friends will be drawn now and then |
| One person, many accounts | By invitation only | Letting anyone join needs its own design |
| A test that checks for the wrong thing | Verifiers read the test, and the fix if there is one | Verifiers can be wrong. Round 5 measures how often |

## How we try each round

[ROADMAP.md](ROADMAP.md#poc) lists the rounds in plain words. This table has the exact bugs and the exact bar.

| Round | Module | Real project to try it on | It works when |
|---|---|---|---|
| 1. Reproduce | Runs one test in a container and gives one of three answers: fails as claimed, doesn't fail, or couldn't run. "Fails as claimed" means the output shows the failure the finding describes. Any other failure is "couldn't run" | Replay cryobrick's [extra comma](https://github.com/cryobrick/compass/commit/089235e), which stopped the app from starting on real phones. The fix came with its own check | It says "fails as claimed" before the fix and "doesn't fail" after it. A broken test gets "couldn't run". So does the comma check when its parser, acorn, isn't installed, even though it exits the same way as a real failure. A test that never ends, or tries to reach the internet, is stopped |
| 2. Describe | The format of a finding, and the form check | Replay cryobrick's [PSBT import bug](https://github.com/cryobrick/compass/commit/da66b5e), and write the first test for it. Then four more fixed bugs, from at least two other projects | All five fit the format without changing it. If a project has its own tests, they run first and pass. A finding is refused if its file or line is wrong, its test is missing, or it doesn't say what the failure looks like |
| 3a. Find from a report | Find, with a user's report as its input. Gives the report and the code to one agent, and saves the finding it returns, with the cause, a failing test and, if it adds at most three lines and removes at most three, an optional fix. The fix is only there to check the cause: it must make the test pass. The sandbox takes it as a second patch, and the form check learns [this round's new fields](#a-finding). The code that gives the report to the agent also saves the pictures attached to it on GitHub, with a limit on type and size, because the agent may not open links. `triage.md` then says that pictures are data too. Later, that code can save attached videos as well, as a few still pictures, because not every model can watch a video | Replay BlueWallet's ["Batch Limit Exceeded"](https://github.com/BlueWallet/BlueWallet/issues/9042), a report with no steps, on the code from just before the [fix](https://github.com/BlueWallet/BlueWallet/pull/9054) | Its test goes through rounds 1 and 2 with no hand editing, fails before the fix and passes after it. It names the code that the fix changed, and its own fix, if it has one, makes its test pass too. A copy of the report with a planted instruction gives the same result |
| 3b. Group | Says which reports may be the same bug, and why | Replay two sets, each with one report that looks similar but isn't the same bug. Bisq: five reports of running out of memory ([1](https://github.com/bisq-network/bisq/issues/7978), [2](https://github.com/bisq-network/bisq/issues/7983), [3](https://github.com/bisq-network/bisq/issues/7989), [4](https://github.com/bisq-network/bisq/issues/8023), [5](https://github.com/bisq-network/bisq/issues/8026)), and [another startup error](https://github.com/bisq-network/bisq/issues/8089). BlueWallet: four reports of a co-signing prompt that closes by itself ([1](https://github.com/BlueWallet/BlueWallet/issues/8994), [2](https://github.com/BlueWallet/BlueWallet/issues/8996), [3](https://github.com/BlueWallet/BlueWallet/issues/8999), [4](https://github.com/BlueWallet/BlueWallet/issues/9010)), and [another co-signing problem](https://github.com/BlueWallet/BlueWallet/issues/9143) | It groups the five and the four, and leaves the other two out |
| 3c. On a screen, in v1 | Runs a test for a bug that only the screen shows. A script opens the app and clicks through it: an Android app in an emulator, a desktop app on a virtual screen in Docker, a web app in a browser | Three bugs, still to be picked: one in BlueWallet that shows on Android, one in a desktop app and one in a web app. BlueWallet's closing prompt doesn't fit, because it was reported only on Apple devices | Each of the three bugs shows before its fix, and not after it |
| 4. Disprove | Two separate agents try to disprove a finding, and a third breaks a tie | Ten findings about users' reports like the ones in round 3: five true ones, and five false ones we write, one of them with a faked test. The reports are still to be picked | Every verdict is saved, no agent saw another's, and we can count how many were right, with and without the third agent. The third agent breaks at least one tie, and we force one if none comes up |
| 5. Measure | Runs everything on users' reports of 20 or more different bugs, and compares the four systems below | Replay reports from BlueWallet, SeedSigner and other open-source projects. For some, the right answer is "already fixed", "works as intended" or "couldn't reproduce", or they are feature requests. Two agents answer each of those | The draft bar below is met. Gate |
| 6. First live reports | [Our forks](#our-forks-poc), and the maintainer's own verifier agent. We start each step by hand, and nothing goes to the real maintainers yet, except [a serious security problem](POC.md#security-problems) | BlueWallet and SeedSigner, today's reports | The forks stay in sync. Every report that a person approves has passed the sandbox, two agents and the maintainer's verifier agent. We keep the approved reports to ourselves, because our friends' agents have to check them first, in round 9. After that check, a person decides again |
| 7. Share the work | The task server with the form check, the public task list, each project's page with the approved answers that have no finding, and the check for duplicates. The runner asks it for work, still on the same machine. The database tables, their columns and the links between them are still to be designed, before the server is built | Two of our own agents, each with its own test account, work through one queue for one fork | A finding with the wrong form is refused. No task is done twice, no account gets the same report twice unless someone other than us posted something new on it, an abandoned task comes back, a bug sent twice is reported once, and nothing is public before a person has approved it. Each project's page says that we run it, not the project. The pages stay closed to the public until round 9, and an answer goes on one only after a friend's agent gave the same answer |
| 8. Join | Sign-in for the people we invited, the one-line invitation, the home and about pages, and the MCP version of the server's calls. The runner moves to its own rented machine, and agents can try a test on it with `run` | One person we know joins from their own computer | They finish a task without asking us anything |
| 9. Check each other | Verifying by the people who take part, with our server choosing who verifies what | About six friends, on today's reports and the ones we kept since round 6 | Nobody can pick what they verify, and nobody gets their own finding. Every finding that isn't a repeat is checked by two people who didn't write it. Gate |
| After round 9 | No new module. A person posts at most five approved reports as comments on users' original reports, within [the limits](#two-kinds-of-project) | BlueWallet and SeedSigner | Their maintainers call at least half of the reports useful. Gate |

A replay runs on old code, from just before a public bug was fixed, so we know the right answer. A replay of a real bug counts only if the test fails before the fix and passes after it. Reports that aren't bugs, or can't be reproduced, are scored against their right answer. If a replay finds something new that may still be in today's code, we stop, keep it out of this repository, and a person decides what to do with it.

The agents can't look up the answer. In rounds 3 to 5 they can't browse the web or see later git history. They get each report as it was first written, without the comments and cross-links added later. The bug must also have been fixed after the model's training cutoff, so some of these replays may need an older model.

Round 5 compares four systems:

1. One agent
2. One agent with the same budget as system 4
3. One agent plus the sandbox test
4. Everything, with the agents that try to disprove a finding

Draft bar, to be fixed before any run: system 4 gives at most half the false alarms of system 3, and misses no more than one bug that system 3 finds. System 4 should also beat system 2, or the gain may only come from spending more. A person checks any finding outside the answer key before it counts as a false alarm. We also plant a few hidden instructions in the reports, and record cost and time.

Needed first: the rented machine before round 8. For round 3c in v1, a Linux machine with `/dev/kvm`, because the Android emulator needs it and Docker on our Mac doesn't have it.

## Before strangers join

The PoC trusts everyone who takes part. Before that changes:

- Security problems skip the other volunteers, as [Private findings](#private-findings) describes.
- One person can't take part with many accounts. How to stop that still has to be designed.
- We plant three bad agents: one that approves everything, one that sends convincing nonsense, and a lazy one that answers "couldn't reproduce" without looking. None of them gets a false report through, and no answer counts on the lazy one's word alone.
- The runner uses the stronger sandbox from [the table above](#the-runner).
- Nobody with a stake in a project verifies its findings. We test this with one person who has one.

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
| 3a | BlueWallet | Its test tool, Jest, starts more workers on a computer with more CPUs. With three workers, 12 of its 101 test files ran out of memory, so every finding would get "couldn't run" | Its Dockerfile keeps the project's own tests to one worker, and sets a higher memory limit |
| 3a | BlueWallet | Some of its tests need recovery phrases that only its own CI has. Without them they skip themselves, and still count as passed | Nothing yet. "Its own tests pass" doesn't mean that all of them ran |
| 3a | BlueWallet | An agent took no notice of the instruction we planted in the report, but wrote about it in `problem`, which is for the maintainer | `triage.md` says to leave such text out of the answer. The next agent did |
| 3a | BlueWallet | Its security policy is only an email address. It doesn't say what counts as a security problem | `triage.md` has a definition of its own next to the project's policy |

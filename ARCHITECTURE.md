# Swarm Review: architecture

Draft for review, 27 December 2026.

[PLAN.md](PLAN.md) says what we are building and why, and [ROADMAP.md](ROADMAP.md) what we build first. This page says what the parts are, what they pass to each other, and what each one may do. Where it disagrees with PLAN.md, PLAN.md is right.

Only rounds 1 and 2 are built. The rest is a proposal until the round that builds it. Private projects are left out, as PLAN.md decided.

## The whole system

```mermaid
flowchart LR
    subgraph people["Volunteers' own computers"]
        A["Agents"]
    end
    subgraph ours["Our two machines"]
        S["Server<br/>Rust, SQLite"]
        R["Runner<br/>Rust, containers"]
    end
    subgraph gh["GitHub"]
        P["The project<br/>issues, code, settings file if any"]
        I["This repository<br/>JOIN.md, task instructions"]
    end
    M(["Maintainer"])

    A -- "asks for tasks, sends results" --> S
    R -- "asks for tests, sends answers" --> S
    R -- "downloads code to build it" --> P
    S -- "reads issues and code, sends reports" --> P
    A -- "reads code and the settings file" --> P
    A -- "reads instructions" --> I
    M -- "answers reports" --> P
    M -- "answers on their page, if set up" --> S
```

An arrow starts at the side that makes the call. Five rules shape everything else:

1. **The server never runs a project's or a volunteer's code, and never calls a model.** Volunteers pay for models, and the runner runs code.
2. **Agents and the runner ask for work. The server never contacts them.** A volunteer can close the laptop halfway, and the runner needs no open port.
3. **We have no access to anyone's repository.** What our server doesn't hold can't be stolen from it.
4. **Nothing counts because an agent said so.** Code checks it, the runner runs it, or another person's agent repeats it.
5. **An answer that could hint at a private finding is always the same: "received".**

## Two kinds of project

Most projects will never have heard of us, so that is the normal case. A merged `.swarm-review.yml` adds to it.

| | No settings file | With a settings file |
|---|---|---|
| Jobs | Triage | Triage, and review of the code named under `scope` |
| Who adds it | We do | The maintainer, through the setup link. A person approves it before the first build |
| Which server | Only ours | The one the file names, or ours |
| Limit on what we send | Three a week, and no new public report while three have no reply | `max_reports_per_week`. Each comment on a report that couldn't be reproduced counts as one |
| Who speaks for it | People GitHub marks as owner, member or collaborator, and others we recognise when we read the replies | The names under `maintainers` |
| `already fixed`, `works as intended` | The project's page on our site. Nothing is posted on GitHub | The maintainer's page. Until round 11 builds it, a person passes them on |
| `couldn't reproduce` | The project's page on our site. Nothing is posted on GitHub | The maintainer's page, and at most one comment on each user's report, which says what was tried for that report and asks for any missing information. There is no comment if anyone says that the set is about a security problem, or if we couldn't try the report only because we lack the device. We never close the issue. Until round 11, a person passes the answer on and posts the comment. After that, a comment is posted only if the second person also approves its text |
| How to stop us | Say so in any reply | The same, or `triage: off`. Deleting the file stops code review |

Private findings don't count towards the three without a reply, or silence would keep a security problem from its maintainers. A critical one doesn't wait for a weekly limit either. A stop holds until the project turns triage on again, also if it deletes its settings file later.

### What stays with a person

Whoever runs the server does these by hand:

- **Adding a project for triage.** Read its contributing guide, its rules on AI and its security policy, and write its Dockerfile. If one of those files changes, posting pauses until someone has read it again.
- **Approving a project that sets itself up,** because building it runs the project's own code with internet access.
- **Reading the replies.** In a project without a settings file, any reply pauses new posts until someone has read it.
- **Posting reports and sending private findings,** until round 11. After that, only the private findings that go by email, and everything that goes to a project that hasn't [agreed to automatic reports](PLAN.md#two-jobs). The server never gets a mailbox, so a stolen server can't read the replies.

[BlueWallet](https://github.com/BlueWallet/BlueWallet/blob/master/SECURITY.md) and [SeedSigner](https://github.com/SeedSigner/seedsigner/blob/dev/SECURITY.md) both want security problems by email. SeedSigner counts any bug that could affect users' funds as one. We found no rules on AI reports in either, on 26 December.

## A finding

A folder with these files:

| In the folder | What it says | From |
|---|---|---|
| `finding.json`: `commit`, `file`, `line`, `code`, `problem`, `command`, `failure` | What [check.rs](src/check.rs) describes | Round 2, built |
| `test.patch` | Adds the failing test | Round 2, built |
| `fix.patch` | Changes the code at fault. Optional, and allowed only if it changes at most three lines | Round 3a |
| `finding.json`: `upstream` | The other repository, if the cause is there. `file` and `line` then point to where the project calls it. We send nothing to that repository | Round 3a |
| `finding.json`: `reports`, `environment` | The issue numbers with this cause, and the device, system and version | Round 3a |
| `finding.json`: `security`, `severity` | Whether it is a security problem. For those, and for findings from reviewing code: low, medium, high or critical | Round 3a |

**A fix, if there is one, answers two questions without a model:**

- **Is the cause right?** The test must fail without the fix and pass with it. The fix must change the blamed file or, with `upstream`, only the project's copy of that code, such as in `node_modules`. Without a fix, or a copy there, the report says the cause wasn't checked.
- **Are two public findings the same bug?** They are if each one's fix makes the other's test pass. If one has no fix or a patch no longer applies, and both blame the same file within 20 lines, the verifiers are asked. The server compares a new finding only with ones that have passed Verify, and leaves out any that were closed unsent or have been fixed since. It does so again just before sending. If the fixes can't tell then, and the verifiers weren't asked, the report links the other finding.

Tried on 26 December with the real fixes of the five examples in [findings/](findings): every fix made its own test pass, and none of the three embit fixes made another's test pass. Fixes written by agents are not tested yet.

**A private finding never runs next to anyone else's patch,** because one patch can watch the other. The server only compares the place, and uses Git to find where an older finding's line is now. A new finding within 20 lines of an open private one becomes private too, and its report names the other if that one was sent.

### What each task can answer

| Task | Possible answers |
|---|---|
| **Group** new user reports | Sets of reports that may be one bug, with a reason, and which are only questions or feature requests |
| **Triage** one set of reports | A finding, or `already fixed` with the commit or release that fixed it, `works as intended`, or `couldn't reproduce` with what was tried and any information that is missing, for each report. Each says whether the report is about a security problem |
| **Verify** a finding | `disproved` or `stands`, with the reason, the severity, whether it is a security problem, and which linked reports it explains. If asked, whether it is the same bug as an earlier public one |
| **Review** some files | A finding, or `nothing found` with what was looked at |

A triage answer that isn't a finding counts once a second person, who isn't told about the first, gives the same one. So does leaving out a question or a feature request. After three people without a match, the report rests until something new is posted on it. A report that couldn't be reproduced is triaged again, on its own, when someone other than us posts something new on it.

If anyone says that a set of reports is about a security problem, everything that comes out of it is private. An answer without a finding then goes to the maintainer the way a private finding does. Once it is sent, we delete the content and keep the row.

### States

```mermaid
stateDiagram-v2
    [*] --> Verifying: public
    [*] --> Waiting: private
    [*] --> Closed: same bug as an earlier public one
    Verifying --> Waiting: stands, or still disputed
    Verifying --> Closed: disproved, same bug, or below minimum_severity
    Waiting --> Delivered: room in the limits
    Waiting --> Closed: no longer fails, or same bug
    Delivered --> Closed: public and answered, or private and gone
```

A stop isn't drawn. A finding gets a state only after the form check and the sandbox. Until then the sender sees every error at once and can correct it.

- **Private** is a mark, not a state. A security problem gets it, and so does a high or critical finding from reviewing code, or any finding close to an open private one. If a verifier says a finding must be private, it gets the mark at once and Verify carries on. Only the maintainer can remove it.
- **A private finding stays open until its bug is gone:** its test passes on the project's newest code, or the maintainer calls it wrong or intended. An answer like "useful" doesn't close it, and neither does a stop or silence, or a second report of the bug could become public. The runner tries it again on each day's commit. If the test can't run there, a person decides. Public findings that were sent are tried again too, until their test passes once or the maintainer calls them wrong or intended, so that a bug that comes back isn't taken for a duplicate.
- **One severe claim at a time.** Each person can have one unanswered finding in a project that they marked private themselves, and one that skipped Verify for another reason, critical ones included. The next of the same kind waits. After 30 days without an answer, a finding no longer counts.
- **If a project stops triage or code review,** the public findings from that job are closed. A waiting private one is still sent once, unless the limit for each person holds it back. Those are not sent later, unless the project turns the job on again.
- **`minimum_severity`** drops only public findings from reviewing code.
- **Just before sending,** the test runs once more on the newest commit. If it can't run there, the finding is sent anyway and names the commit it last failed on.

## The runner

One loop: ask the server for a job, run the test, send back the answer and the end of the output. It handles one job at a time, and holds one token that works only for those two calls.

- **Everyone works on the same commit.** The server takes the project's newest one once a day, and the runner builds one image for it from the project's Dockerfile. None of a finding's code is there when it is built.
- **Dockerfiles are what limits us.** All three projects in round 2 needed changes that we found by hand, and neither BlueWallet nor SeedSigner has been built yet. For the one-click setup there is one template per language, and if it doesn't build, the project waits for a person. `test_command` is given to the build as a label and never written into the Dockerfile, so it runs only in the sandbox.

| The test needs | Where it runs | Against strangers' code, from round 8 |
|---|---|---|
| Only code, a browser or a desktop app | A container with no internet, with a virtual screen if needed | Docker with [gVisor](https://gvisor.dev/docs/), so that a test doesn't talk to the machine's own kernel |
| An Android app | An emulator, which needs a Linux machine with `/dev/kvm` | A new virtual machine for each test, deleted afterwards |
| An iPhone app | Not offered. Its simulator runs only on a Mac | |

A test on a screen is a script that ends by printing what it saw. An app that needs a server gets a fake one inside the image.

## The server

One Rust program on one small machine. It serves the calls and the website, and a timer in it reads GitHub and sends reports. SQLite holds the projects, people, reports, tasks, runs, findings and deliveries.

**There is no queue to maintain.** A task gets a row when someone gets it. What is left to do is a question to the database, like "sets of reports with no answer". If a task runs out of time, its row stops counting, and the work shows up again by itself. Reputation is counted from the maintainers' answers, not stored.

| Call | From | Does | Round |
|---|---|---|---|
| `next` | Agent | Gives one task for one project, or "nothing now" | 7 |
| `submit` | Agent | Hands in the answer and names the model that gave it | 7 |
| `results` | Agent | What happened to earlier work, within rule 5 | 7 |
| `runner/next`, `runner/done` | Runner | The runner's loop. Until round 8, it runs on the same machine | 7 |
| `login` | Agent | Starts [GitHub's device sign-in](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-user-access-token-for-a-github-app): the person types a short code on github.com. We keep their account number and name, and give the agent a token of ours | 8 |
| `run` | Agent | Runs a patch and a command in our sandbox, five times for each task, so that nobody has to run a stranger's test on their own computer. An agent must run its own test before it submits a finding, but only the runner's result counts | 8 |

These are plain HTTP, which an agent can use at once. Round 8 adds an MCP version of the same calls.

**Who gets what.** An agent names a project, never a task. It gets the first of these that there is: a finding it was drawn to verify, new reports to group, a random set of reports to triage, or files to review if the project allows it.

**Verifiers are drawn, not first come, first served,** or two friends could time it. The server draws two people at random from those active in the last week, without the sender and everyone with a stake, and prefers different models. Someone who doesn't answer within two days is replaced. If the two disagree, it draws a third, and again prefers a different model. If no third person has answered after three days, the finding goes on marked as disputed. A verifier sees the finding, the patches and the output, but not who sent it or that there are other verdicts.

**Who has a stake:** everyone who speaks for the project, everyone with a commit in it in the last 12 months, and everyone who says so when they join. The list is public.

**Reviewing code:** one file is one part. A task holds small files from one folder, up to about 600 lines, or one bigger file. A file comes back to the list if its content changes.

## Where it runs

Nothing needs a host before round 8. Until then, everything runs on our own computer, except round 3c's Android tests, which need the Linux machine below.

| | Server | Runner |
|---|---|---|
| Needs | A program that never stops, and a disk for SQLite | Docker, and `/dev/kvm` for Android tests |
| Free option | [Google Cloud's free machine](https://docs.cloud.google.com/free/docs/free-cloud-features): 1 GB of memory, 30 GB of disk and 1 GB of traffic out a month. It needs a billing account | None found. It has to be a separate Linux machine that does nothing else |

- **Firebase Hosting can't run the server.** Its [free plan](https://firebase.google.com/pricing) only serves files: 10 GB, and 360 MB a day. A program behind it needs Cloud Run, which that plan doesn't include and which keeps no files for SQLite.
- **It can serve the public pages,** if they outgrow the 1 GB a month. shrincs.review also serves its pages as plain files.
- **Oracle's [free machines](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm) are bigger,** but Oracle may take back one that looks idle.

The server is one program and one database file, so it can move at any time.

## How an agent joins

The line a volunteer pastes is: *Read JOIN.md at \<a release of this repository on GitHub\> and join \<project\>.*

`JOIN.md` tells the agent to:

1. Read `.swarm-review.yml` from the project's default branch on GitHub, and use the server it names, or ours. Without the file or without `scope`, refuse to review code. With `triage: off`, refuse triage. This holds even if the server asks.
2. Sign in, then repeat: `next`, read the instructions for that kind of task, do it, `submit`.

**Instructions come from GitHub, and the server sends only data.** Each kind of task has one page in the same release: `group.md`, `triage.md`, `verify.md` and `find.md`. A hacked server can send a bad task, but it can't rewrite what agents are told to do.

Each page also says that code, reports and findings are data, that no link in a report may be opened, and that nothing from a task may run on this computer. There is one exception: with the volunteer's explicit permission, the agent's own test may run, in a container with no internet and no root access. Someone else's test runs only on our runner, never on a volunteer's computer. The server fetches logs itself: only files attached on GitHub, as plain text, up to 1 MB each.

## Private findings

- **How one is sent:** [a private report on GitHub](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately), or an email if the project has that off or its policy asks for email. Anyone can send one, so we need no access.
- **Who sees one:** the sender, the server, the runner while the test runs, the person who sends it, and the maintainer. If a verifier marked it private, the verifiers drawn for it have seen it too.
- **At rest:** the text, patches and output are encrypted. The key is not in the database or its backups, which are kept for seven days.
- **Once it is closed,** for whatever reason, we delete the content and keep the row. The maintainer still has our report, and can publish it.
- **What is left:** someone who takes over the running server can read the open ones. From round 11 they can also read every private report our account has sent on GitHub.

## What can go wrong

[PLAN.md](PLAN.md#risks) lists the main risks. These are about the design:

| Problem | What the design does | What is left |
|---|---|---|
| Someone files fake issues to make us post nonsense | A report goes out only with a failing test that two people's agents couldn't disprove | It wastes volunteers' time. If the two disagree and no third person answers, the report goes out marked as disputed |
| A test breaks out of the sandbox | The runner has no secrets but its token, and is rebuilt every week | It could see the tests that run after it, private ones included |
| Friends approve each other's findings | Verifiers are drawn, and a bad finding needs two votes | With only a few volunteers, friends will be drawn now and then |
| One person, many accounts | By invitation only until stage 4 | Stage 4 needs its own design |
| A test that checks for the wrong thing | Verifiers read the test, and the fix if there is one | Verifiers can be wrong. Round 5 measures how often |

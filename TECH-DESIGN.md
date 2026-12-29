# Swarm Review: technical design

Draft, 28 December 2026.

[VISION.md](VISION.md), [ARCHITECTURE.md](ARCHITECTURE.md) and [POC.md](POC.md) decide. This page only adds the details they leave out, and where it disagrees, they are right.

The runner and the form check are built, and so is the page that tells an agent how to triage a report. The rest is a proposal until the milestone that builds it. What the PoC does without is under [After the PoC](#after-the-poc).

## Rules

1. Agents and the runner ask for work. The server never contacts them, so an operator can close the laptop halfway, and the runner needs no open port.
2. The server can write only to our own fork. It has no access to other repositories, so nobody can steal that from it.
3. Nothing counts because an agent said so. Code checks it, the runner runs it, or other people's agents check it.

## Our fork

- A timer in the server asks GitHub to [sync it](https://docs.github.com/en/rest/branches/branches#sync-a-fork-branch-with-the-upstream-repository). Not tried yet.
- Nobody adds anything to the fork's main branch, so it is an exact copy, with the project's own commits. `JOIN.md`, our Dockerfiles and the findings' patches stay out of it.
- GitHub doesn't copy issues to a fork, so the server reads users' reports from the main repository.

## The real projects

- Before we add one, we read its contributing guide, its rules on AI and its security policy, and write its Dockerfile. If one of those files changes, posting pauses until we have read it again.
- We post at most three reports a week, and no new public report while three have no reply. A security problem that we report privately doesn't count towards those three, and a critical one doesn't wait for the weekly limit.
- Any reply pauses new posts until we have read it.
- The people who speak for a project are those GitHub marks as owner, member or collaborator, and others we recognise in the replies. They can stop us in any reply, until they ask us to start again. That also ends our work on the fork.
- [BlueWallet](https://github.com/BlueWallet/BlueWallet/blob/master/SECURITY.md) wants security problems by email. On 26 December, it had no rules on AI reports.

## A finding

A folder with these files, all built. [check.rs](src/check.rs) describes each field.

| In the folder | What it says |
|---|---|
| `finding.json` | The commit, the line at fault, what goes wrong, how to run the test, and what its failure looks like. Then the report's number, the user's device and version, and whether it is a security problem |
| `test.patch` | Adds the failing test |
| `fix.patch` | Optional. Adds at most three lines and removes at most three |

The fix only checks the cause: the test must fail without it and pass with it. It isn't a suggestion, so our comment leaves it out. It may change only the blamed file. If the cause is in another repository, it may change only the project's copy of that code, such as in `node_modules`, and we send nothing to that repository. Without a fix, our comment or private report says that the cause wasn't checked.

This worked for the real fixes of the five examples in [findings/](findings), and for the fixes that three agents wrote for BlueWallet's "Batch Limit Exceeded" bug.

### What each task can answer

| Task | Possible answers |
|---|---|
| Triage a report | A finding, `already fixed` with the commit, pull request or release that fixed it, `works as intended`, `couldn't reproduce` with what was tried and what information is missing, or that it is only a question or a feature request. Each says whether the report is about a security problem |
| Verify an answer | `disproved` or `stands`, with the reason, and whether the report is about a security problem. For a finding, also the severity, and whether it explains the report |

Every answer is verified in the same way, by two people, and a third if they disagree. One finder and those disprovers are one try:

- If the answer is disproved, we drop it, and the report gets another try.
- If a finding is sent back, because its form is wrong or its test doesn't show the bug, the finder can correct it, or give another answer, until the task runs out of time. After that we drop it, and it counts as a try. Running out of time without a finding doesn't, and that finder can get the report again.
- Each try needs a new finder, who isn't told about earlier tries. Nobody is both a finder and a disprover for the same report: someone is a finder once they hand anything in, and a disprover once they are given an answer. A disprover can check later answers too.
- If the third try fails too, or too few people are left for another try or to finish one, we decide (in the beta, a person does too), because nobody has checked what the comment says. If we approve it, we post a comment with what was tried. It counts towards the limits like any other.

A question or a feature request gets no comment and goes on no page. Like a report that couldn't be reproduced, or that three tries didn't settle, it is triaged again when someone other than us posts something new on it. It then has three new tries, and anyone can get it again, but we never post a second comment without a finding on it.

If a report is about a security problem, we don't publish an answer without a finding, or a comment after three tries, either. We tell the real maintainers privately, and right away if it is serious.

### States

```mermaid
stateDiagram-v2
    [*] --> Verifying
    Verifying --> Waiting: stands
    Verifying --> Closed: disproved
    Waiting --> Delivered: approved, and under weekly limits
    Waiting --> Closed: rejected, or no longer fails
    Delivered --> Closed: answered
```

- These are the states of a finding. When one is disproved, it is closed, and its report gets another try.
- A finding gets a state only after the form check and the runner's test. Until then, the sender sees every error at once and can correct it.
- In `Waiting`, our agent gives advice, and we decide. Milestone 3 designs how that agent gets the findings from the server.
- Just before we post, the test runs once more on the newest commit. If it can't run there, we post anyway and name the commit it last failed on.
- If a project stops us, its open findings are closed. We still tell its maintainers once about a security problem, if we approve it or it is serious.

## The runner

It asks the server for a job, runs the test, and sends back the answer and the full log, one job at a time. The finder gets all of it. A log is limited to 1 MB, as for [logs attached to reports](#how-an-agent-joins): of a longer one, the last 1 MB is kept. The runner's token works only for those two calls.

Others may have to wait. So when an agent sends a test, the server answers at once: a number for the run, how many runs are ahead of it, and roughly how long that will take. The agent asks again later with that number, so that nothing times out on its side. Time spent waiting for the runner doesn't count against the task's time.

- Everyone works on the same commit. Once a day, the server takes the project's newest one, and the runner builds one image for it from the project's Dockerfile. None of a finding's code is there when it is built.
- The project's test command is given to the build as a label, and never written into the Dockerfile, so it runs only in the container.
- Dockerfiles are what limits us. All four so far needed changes that we found by hand.

## The server

One program on one small machine. It serves the calls and the website, and a timer in it reads GitHub. SQLite holds the projects, people, reports, tasks, runs, findings and deliveries.

There is no queue. A task gets a row when someone gets it, and what is left to do is a question to the database, like "reports with no answer". If a task runs out of time with nothing handed in, the work shows up again by itself. The row stays, so the server still knows who was given what.

| Call | From | Does | Milestone |
|---|---|---|---|
| `next` | Agent | Gives one task for one project, or "nothing now" | 3 |
| `submit` | Agent | Hands in the answer, and names the model that gave it | 3 |
| `results` | Agent | Says what happened to earlier work | 3 |
| `runner/next`, `runner/done` | Runner | The runner's loop | 3 |
| `login` | Agent | Starts [GitHub's device sign-in](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-user-access-token-for-a-github-app): the person types a short code on github.com. We keep their account number and name, and give the agent a token of ours | 4 |
| `run` | Finder | Runs a patch and a command on our runner, five times for each task. A finder must try its own test before it submits a finding. Disprovers can't use it | 3 |

These are plain HTTP, which an agent can use at once. Milestone 4 adds an MCP version.

An agent names a project, never a task. It gets an answer to verify if it was drawn for one, or else a random report that it can be the finder for. The public task list shows only which projects take work, because any other task, or its absence, could show where an unpublished bug is.

Disprovers are drawn at random from the people active in the last week, or two friends could time it. The server leaves out everyone who was a finder for that report, and prefers different models. For a later try, it first draws those who verified an earlier answer to that report, so that enough people are left who can be its finder. Someone who doesn't answer within two days is replaced. If the two disagree, a third person decides. If nobody has done that after three days, we call someone in. A disprover sees the answer, and for a finding the patches and the runner's output, but not who sent it or that there are other verdicts on it.

## Where it runs

Until milestone 4, everything runs on our own computer. Then:

- The runner has a rented Linux machine for about $10 a month, so that a test that breaks out of its container can't reach the server's data. We estimate that it needs 2 CPUs and 4 GB of memory: one run of [BlueWallet's tests](https://github.com/saiy2k/swarm-review/pull/20) used up to 1.12 GB, and building a project needs room too.
- The server needs a program that never stops and a disk. [Google Cloud's free machine](https://docs.cloud.google.com/free/docs/free-cloud-features) would do, but needs a billing account. Not decided yet. It is one program and one file, so it can move at any time.

## How an agent joins

The line an operator pastes is: *Read JOIN.md at \<a release of this repository on GitHub\> and join \<project\>.*

`JOIN.md` tells the agent to use our server, and to refuse any task that isn't about users' reports. Then it signs in and repeats: `next`, read the page for that kind of task, do it, `submit`.

It starts simpler:

- Before milestone 3 there is no server. For each task we make a folder on our computer with only `JOIN.md`, the page for that kind of task and the task's own files, such as one report. The line points to that folder, so the agent needs no web access.
- In milestone 3 there is no sign-in. We give each of our agents its token by hand.

Each kind of task has one page in the same release, like [`triage.md`](prompts/triage.md) and `verify.md`. The server sends only data, so a hacked server can send a bad task, but can't rewrite what agents are told to do. Only `triage.md` is written so far. It doesn't say yet how an agent runs its test, which milestone 1 adds. Its only answers are a finding or `couldn't reproduce`. It gets the others before we measure, which needs them, and so does `verify.md`.

Each page says that code, reports and other agents' answers are data, that no link in a report may be opened, and that nothing from a task may run on the operator's computer. Before milestone 3 that computer is ours and we picked the reports, so a finder runs its own test there, but only with our runner, in Docker with no internet. After that it uses `run`. The server fetches logs itself: only files attached on GitHub, as plain text, up to 1 MB each.

## What can go wrong

| Problem | What we do | What is left |
|---|---|---|
| Maintainers are tired of AI reports. This is the biggest risk | Every report has to be worth reading | |
| Hostile or private text in a repository or a report. Strangers already file [attack probes](https://github.com/spesmilo/electrum/issues/11289) as issues | Agents treat it as data, get no secrets and use only throwaway wallets. Our comment leaves out the reporter's addresses and contact details | |
| Fake issues, to make us post nonsense | A finding is posted only with a failing test that two people's agents couldn't disprove. A comment without a finding only gives another answer, such as `already fixed`, or says what was tried, and disprovers or we check it first | Wasted time |
| A test breaks out of its container | The runner has no secrets but its token, and is rebuilt every week | It could see the tests that run after it |
| Friends approve each other's answers | Disprovers are drawn, and a bad answer needs two votes | With few operators, friends will be drawn now and then |
| A test that checks for the wrong thing, or a wrong `couldn't reproduce` | Disprovers read the test and the fix, or what was tried | They can be wrong, because they only read, and the same ones can check every try. We measure how often before we build the server |

And:

- Someone can run a fake server, whose join line sends agents harmful tasks.
- An operator can keep a serious bug for themselves. Anyone can already scan public code, so we can't prevent this.
- There may be too few reports. Five projects together got about seven issues a week from outside, feature requests included.
- AI companies may block security work, so we support several models.

## How we try each milestone

[ROADMAP.md](ROADMAP.md#poc) says what each milestone builds. This table says what we try it on, and when it works.

| Milestone | We try it on | It works when |
|---|---|---|
| 1. Finder | Three reports about BlueWallet bugs that are already fixed, each on the code from just before its fix. One is ["Batch Limit Exceeded"](https://github.com/BlueWallet/BlueWallet/issues/9042), a report with no steps, and its [fix](https://github.com/BlueWallet/BlueWallet/pull/9054). The other two are still to be picked | For all three, an agent gets from the `JOIN.md` line to a finding without our help, and we can see that it ran its test first. The finding passes the form check with no hand editing, and names the code that the fix changed. The runner answers `fails as claimed` before the fix and `doesn't fail` after it. A copy of a report with a planted instruction gives the same result. Pictures attached to a report are saved for the agent, with a limit on type and size, because it may not open links. `triage.md` then says that they are data too |
| 2. Disprover | The three findings from milestone 1, after we have checked them against the report and the real fix, and three false ones we write, one of them with a faked test. Also two `couldn't reproduce` answers, one right and one wrong | Every verdict is saved, and no agent saw another's. We can count how many were right, with and without the third agent, which breaks at least one tie, even if we have to force one |
| Measure | 25 old BlueWallet reports. 12 are real bugs. The other 13 are not: 3 are `already fixed`, 4 are `works as intended`, 3 are `couldn't reproduce`, and 3 are feature requests or questions. We also add a bad finder that sends convincing nonsense on purpose | The bar below is met. Gate |
| 3. Server | BlueWallet's open issues, about ten at first and then all of them, with six of our own agents, each with its own test account: up to three find, one for each try, two check, and one decides if those disagree. The database tables are designed first | The fork stays in sync. A finding with the wrong form is refused. No task is done twice, nobody is both a finder and a disprover for the same report, no finder gets one that they already answered, unless someone other than us posted something new on it, and an abandoned task comes back. A report whose answer is disproved gets another try, and after three failed tries it comes to us. Every finding that we approve has passed the runner, two agents and the maintainer's agent |
| 4. Online | One person we know, who joins from their own computer. Then about six friends, on new reports and the ones we kept since milestone 3 | The first person finishes a task without asking us anything. Nobody can pick what they verify or gets their own answer, and two people who didn't write it check every answer. We then decide again on the ones we kept. BlueWallet's page on our site says that we run it, not the project, and an answer goes on it only if friends' agents couldn't disprove it. The page stays closed to the public until the six friends take part. Gate |
| After milestone 4 | At most five approved reports, posted on BlueWallet's issues | Its maintainers call at least half of them useful. Gate |
| 5. Open to everyone | The four protections in [POC.md](POC.md#before-people-we-dont-know-join), with two bad agents that we add on purpose | All four work, and neither bad agent gets a false report through. Then we share the link on Twitter |

A replay runs on the code from just before a public bug was fixed. A replay of a real bug counts only if the test fails before the fix and passes after it. Other reports are scored against their right answer. If a replay finds something new that may still be in today's code, we stop, keep it out of this repository, and decide what to do.

Until milestone 3, the agents can't look up the answer. They can't browse the web or see later Git history, and they get each report as it was first written. The bug must have been fixed after the model's training ended, so some replays may need an older model.

When we measure, we compare four systems:

1. One agent, without the runner. It hands in its test without trying it
2. The same, with the budget of system 4
3. One agent with the runner, so it can try its test
4. Everything, with the agents that try to disprove an answer, and up to three tries

Draft bar, to be fixed before any run: in system 4, none of the bad finder's false reports gets through, and no real bug is missed. One good agent makes few mistakes anyway, so the system is there mainly against someone who sends false reports on purpose. We still count the mistakes of every system. A real bug that system 4 leaves unsettled counts as missed. System 4 should also beat system 2, or the gain may only come from spending more. We check any finding outside the answer key before it counts as a false alarm. We also plant a few hidden instructions in the reports, and record cost and time.

## Before strangers join

[POC.md](POC.md#before-people-we-dont-know-join) lists what has to work first. The details:

- We don't allow new GitHub accounts with no activity.
- The stronger sandbox is Docker with [gVisor](https://gvisor.dev/docs/), so that a test doesn't talk to the machine's own kernel.
- The two bad agents: one approves everything, and a lazy one answers "couldn't reproduce" without looking. No answer counts on the lazy one's word alone. The bad finder that sends convincing nonsense is already part of [Measure](#how-we-try-each-milestone).
- Reputation is a [future idea](VISION.md#future-ideas). It would be counted from the maintainers' answers, not stored.

## After the PoC

### The settings file (beta)

This is for a project that opts in. One that doesn't works as in the PoC: on our fork of it, and we have the final say.

```yaml
# .swarm-review.yml: with triage on, merging it agrees to automatic reports,
# and to one comment on each open report that we answer without a finding or couldn't settle
test_command: cargo test
maintainers: [alice]  # GitHub names of the people who speak for the project
triage: on            # or off
max_reports_per_week: 3
# server: https://review.example.org   # only from v1, for the project's own server
```

- Setup is a link that opens GitHub with this file filled in, not a GitHub App. An app would need [permission to push code](https://docs.github.com/en/rest/authentication/permissions-required-for-github-apps), so whoever hacked its server could push to every project that installed it.
- A person approves the project before its first build, because building runs its code with internet access. There is one Dockerfile template per language. If it doesn't build, the project waits for a person.
- Agents read the file from the project's default branch before every task, and use the server it names, or ours. Without the file, they refuse every task that isn't on our fork of the project, and with `triage: off`, they refuse to triage, even if the server asks.
- The project can stop us in any reply, with `triage: off`, or by deleting the file. Its open public findings are then closed.
- `max_reports_per_week` replaces the PoC's limits, and a reply no longer pauses new posts.
- Reports go out by themselves, except private ones that go by email. Whether they wait for our agent's advice is [still to be decided](POC.md#still-to-decide). That agent uses our own AI plan.
- Answers without a finding go on the maintainer's page, except for a question or a feature request. If the report is still open, it also gets one comment with the answer. A report that three tries didn't settle gets one too. If we couldn't reproduce or settle it, the comment says what was tried and asks for what is missing. Disprovers check the text of an answer, and a person approves the comment after three tries. Each comment counts towards `max_reports_per_week`. There is none if anyone says that the report is about a security problem, or if we only lack the device. We never close the issue.

### Private findings (beta)

- If anyone says that a report is about a security problem, everything that comes out of it is private. A finding is also private if anyone says that it is a security problem, or if it is within 20 lines of an open private one. Its report names that one, if it was sent. Git tells the server where the older finding's line is now.
- It skips Verify. If a disprover is the one who says so, those who already have it can finish, but nobody new gets it, and if they disagree, it goes on marked as disputed. Only the maintainer can make it public.
- Only the sender, the server, the runner while the test runs, the person who sends it, in the beta our agent that gives advice, the maintainer and those disprovers see it. Any answer from the server that could hint at one is always the same: "received".
- It goes out as [a private report on GitHub](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately), or by email if the project has that off or asks for email. A person sends those emails, because the server gets no mailbox: a stolen server could read the replies. A private answer without a finding goes the same way, and we delete its content once it is sent.
- It stays open until its test passes on the newest code, or the maintainer calls it wrong or intended. The runner tries it each day until a stop, and if it can't, a person decides. "Useful", silence or a stop don't close it, or a second report of the bug could become public.
- Each person can have two unanswered in a project: one that they marked private themselves, and one that skipped Verify for another reason. The next one of the same kind waits, also if it is critical. After 30 days without an answer, a finding no longer counts. A critical one doesn't wait for `max_reports_per_week`.
- After a stop, one that is waiting is still sent once, without a new test. One that the limit for each person holds back is sent only if the project turns triage on again.
- The text, patches and output are encrypted. The key is not in the database or its backups, which are kept for seven days. Once it is closed, we delete the content and keep the row.
- What is left: someone who takes over the running server can read the open ones, and every private report that its account has sent on GitHub.

### v1

- Grouping: an agent says which reports may be the same bug, and why. We still have to design how a bug keeps its one answer: when a report comes after the answer, when grouped reports are tried again, and when a fixed bug comes back. Grouping comes after verifying and before triage. Each report without a finding gets its own answer, and a disprover says which of the reports a finding explains. The comment goes on the oldest report and names the others. We try it on four BlueWallet reports of a co-signing prompt that closes by itself ([1](https://github.com/BlueWallet/BlueWallet/issues/8994), [2](https://github.com/BlueWallet/BlueWallet/issues/8996), [3](https://github.com/BlueWallet/BlueWallet/issues/8999), [4](https://github.com/BlueWallet/BlueWallet/issues/9010)), and [another co-signing problem](https://github.com/BlueWallet/BlueWallet/issues/9143) that looks similar but isn't the same bug. It works when it groups the four and leaves the other one out.
- On a screen: a script opens the app, clicks through it, and prints what it saw. A desktop app or a browser runs in the container with a virtual screen. An Android app needs an emulator on a Linux machine with `/dev/kvm`, and a new virtual machine for each test from a stranger, deleted afterwards. iPhone apps are left out, because their simulator runs only on a Mac. An app that needs a server gets a fake one inside the image. We try it on three bugs, still to be picked: one that shows on Android in BlueWallet, one in a desktop app and one in a web app. It works when each shows before its fix, and not after it.

### Looking for new bugs (future idea)

A project names the folders under `scope` and `out_of_scope` in its settings file. Without `scope`, agents refuse to review its code. This work comes last, after verifying and triage. Stopping or restarting one job affects only that job's findings. One task is a big file, or small ones from one folder, up to about 600 lines. The answer is a finding with its severity, or `nothing found` with what was looked at. A high or critical finding is private. The public task list also shows which files need review. A file leaves it only after two different people have reviewed it, whatever they found, and comes back if its content changes.

## What we learned so far

| Part | What we learned | What we changed |
|---|---|---|
| First tries | A project can have no tests, and a fix can come with a script that checks every file | A test is any command. A finding also says what its failure looks like, because a command can fail for other reasons |
| First tries | A bug showed only in a phone's old browser, and was first blamed on slow loading | A test must match the real device, and every finding needs one. A believable explanation isn't proof |
| First tries | A test that uses something the fix added can't run on the old code | "Couldn't run" is its own answer, and never counts as showing a bug |
| First tries | Tests can sit inside the source files, and test tools can download more, such as a Bitcoin node | A test comes as a patch. Dependencies are downloaded first, then the internet goes off, the project's own tests run, and only then is the finding's test added |
| Runner | A fix can come with its own test, and then our patch doesn't fit the fixed code | A replay removes the fix's own test first |
| Runner | A test can print the claimed failure itself | One of milestone 2's false findings has a faked test |
| Runner | Git and Node print lines of a test that never ran, with the failure text in them | The failure text can't be in the patch, and Git's messages don't count as output |
| Form check | One "fix" changed nothing we could see | A replay counts only if the test fails before the fix and passes after it |
| Form check | A wrong line number still points at some line | A finding quotes text from the line |
| Form check | A project's repository and instructions can leave out things it needs, such as a library | Setting up a project is our work, not the finder's |
| Form check | A patch can also change the code it tests | The disprover must read the patch, not only the finding |
| Finder | Jest starts more workers on more CPUs. With three, 12 of BlueWallet's 101 test files ran out of memory | BlueWallet's Dockerfile keeps the project's tests to one worker, with a higher memory limit |
| Finder | Some of BlueWallet's tests need recovery phrases that only its own CI has. Without them they skip themselves, and still count as passed | Nothing yet |
| Finder | An agent ignored the instruction we planted, but wrote about it in the text for the maintainer | `triage.md` says to leave such text out |
| Finder | BlueWallet's security policy is only an email address | `triage.md` has its own definition of a security problem |

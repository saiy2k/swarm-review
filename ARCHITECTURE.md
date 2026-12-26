# Swarm Review: architecture

Draft for review, 26 December 2026.

[PLAN.md](PLAN.md) says what we are building and why, [FLOW.md](FLOW.md) shows the path of one finding, and [ROADMAP.md](ROADMAP.md) says what we build first. This page says what the parts are, what they pass to each other, and what each one may do. Where it disagrees with PLAN.md, PLAN.md is right.

Only `check.sh` and `reproduce.sh` exist. The rest is a proposal until the round that builds it, and each round may change it. Private projects are left out, as PLAN.md decided.

## The whole system

```mermaid
flowchart LR
    subgraph people["Volunteers' own computers"]
        A["Agents"]
    end
    subgraph ours["Our two machines"]
        S["Server<br/>Rust, SQLite"]
        R["Runner<br/>reproduce.sh, containers"]
    end
    subgraph gh["GitHub"]
        P["The project<br/>issues, code, settings file if any"]
        I["This repository<br/>JOIN.md, task instructions"]
    end
    M(["Maintainer"])

    A -- "asks for tasks, sends results" --> S
    R -- "asks for tests, sends answers" --> S
    S -- "reads issues and code, sends reports" --> P
    A -- "reads code and the settings file" --> P
    A -- "reads instructions" --> I
    M -- "answers reports" --> P
    M -- "answers on their page, if set up" --> S
```

An arrow starts at the side that makes the call. Five rules shape everything else:

1. **The server never runs a project's or a volunteer's code, and never calls a model.** Volunteers pay for models, and the runner runs code.
2. **Agents and the runner ask for work. The server never contacts them.** A volunteer can close the laptop halfway, and the runner needs no open port.
3. **We have no access to anyone's repository.** Triage starts without asking, so there is nobody to give us any. And what our server doesn't hold can't be stolen from it.
4. **Nothing counts because an agent said so.** Code checks it, the runner runs it, or another person's agent repeats it.
5. **An answer that could hint at a private finding is always the same: "received".**

## Two kinds of project

Most projects will never have heard of us, so that is the normal case. A merged `.swarm-review.yml` adds to it.

| | No settings file | With a settings file |
|---|---|---|
| Jobs | Triage | Triage, and review of the code named under `scope` |
| Who adds it | We do | The maintainer, through a link that opens GitHub with the file filled in |
| Which server | Only ours | The one the file names, or ours |
| Limit on what we send | Three a week, and no new public report while three have no reply | `max_reports_per_week` |
| Who speaks for it | People GitHub marks as owner, member or collaborator, and others we recognise when we read the replies | The names under `maintainers` |
| Security problems | GitHub's private reporting, or email if that is off or its security policy asks for email | The same |
| `already fixed`, `works as intended`, `couldn't reproduce` | The project's page on our site. Nothing is posted on GitHub | The maintainer's page. Until round 11 builds it, a person passes them on |
| How to stop us | Say so in any reply | `triage: off`. Deleting the file stops code review |

- **A project that never replies gets three reports, and no more.** Private findings don't count towards those three, or silence would keep a security problem from its maintainers.
- **A critical private finding skips the project's limits** and is sent at once. The limit for each person, [below](#states-of-a-finding), still holds.
- **If a project stops us,** waiting public reports are deleted. A waiting private finding is sent once, privately, and then deleted. The stop holds until the project turns triage on again, also if it deletes its settings file later.
- **A settings file without `scope`** only sets the rules for triage.

### What stays with a person

Whoever runs the server does these by hand. They are rare, and a mistake here costs trust.

- **Adding a project for triage.** Read its contributing guide, its rules on AI and its security policy, and write its Dockerfile. If one of those files changes, posting there pauses until someone has read it again.
- **Reading the replies** in a project without a settings file. Any reply pauses new posts there until someone has read it. Code can't do this alone: SeedSigner names two people for security reports, and GitHub marks one of them only as a contributor.
- **Sending private findings.** All of them until round 11, and after that the ones that go by email. The server never gets a mailbox, so a stolen server can't read the replies.
- **Posting, until round 11.** Reports go out from the GitHub account of the person who runs Swarm Review, and say that AI was used. In round 11, a separate Swarm Review account takes over. GitHub's [terms](https://docs.github.com/en/site-policy/github-terms/github-terms-of-service) allow each person one such account for automated work.

What the two test projects ask for, read on 26 December:

| | BlueWallet | SeedSigner |
|---|---|---|
| Rules on AI reports | None found in its contributing guide or `CLAUDE.md` | None found. It has no contributing guide |
| Security problems | [An email address](https://github.com/BlueWallet/BlueWallet/blob/master/SECURITY.md) | [Email with full details](https://github.com/SeedSigner/seedsigner/blob/dev/SECURITY.md), also for "any bug that could potentially affect the security of users' funds" |
| What a report should have | Phone model, system version and app version | The version, the impact and the steps, for security problems |

So each project's own policy decides what counts as a security problem there.

## What the parts pass around

### A finding

A folder, as [check.sh](check.sh) reads it today, plus what later rounds need:

| In the folder | What it says | From |
|---|---|---|
| `finding.json`: `commit`, `file`, `line`, `code`, `problem`, `command`, `failure` | What `check.sh` describes | Round 2, built |
| `test.patch` | Adds the failing test | Round 2, built |
| `fix.patch` | Changes the code at fault. A finding from a user's report must have one, unless that code is outside the project's folder. Any other may | Round 3a |
| `reports`, `environment` | The issue numbers with this cause, and the device, system and version | Round 3a |
| `security` | Whether it is a security problem | Round 3a |
| `severity` | low, medium, high or critical. For security problems, and for findings from reviewing code | Round 3a |

### Why a fix comes with it

One extra file answers two open questions, and no model is needed.

- **Is the cause right?** The test must fail without the fix and pass with it. The fix must change the blamed file or, for a cause in another repository, only the project's copy of that code.
- **Are two public findings the same bug?** They are if each one's fix makes the other's test pass. It must hold both ways, or a fix that switches off half the app would match everything.

`reproduce.sh` gets the fix as a second patch in round 3a. Today the two can be joined into one file, but that is refused if the fix contains the failure text, which is forbidden only in the test.

Tried on 26 December with the real fixes of the five examples in [findings/](findings). Every fix made its own test pass. On one commit that has all three embit bugs, each fix made only its own test pass, in all nine pairs. Fixes written by agents are not tested yet.

**When that can't tell:** if one of two public findings has no fix, or a patch no longer applies, the server compares the place: the same file, within 20 lines. If they are that close, the verifiers are asked whether it is the same bug.

**Private findings never run next to anyone else's patch,** because one patch can watch the other and give away what it saw. If either finding is private, the server compares only the place, and runs nothing:

- A new finding close to an earlier private one counts as a match, and the maintainer gets both.
- A new private finding close to an earlier public one goes on by itself, and its report names the other.

**A cause in another repository:** `file` and `line` point to where the project calls the broken code, and `problem` names the other repository. The fix changes the copy inside the project's folder, such as `node_modules`. If the copy lives elsewhere, the finding needs no fix, and the report says the cause wasn't checked. We send nothing to the other repository, because the user didn't file it there.

### What each task can answer

| Task | Possible answers |
|---|---|
| **Group** new user reports | Sets of reports that may be one bug, with a reason, and which are only questions or feature requests |
| **Triage** one set of reports | A finding, or `already fixed`, `works as intended` or `couldn't reproduce`, with what was tried |
| **Verify** a finding | `disproved` or `stands`, the reason, whether it is a security problem and how severe, which linked reports it really explains, and, if asked, whether it is the same bug as an earlier public one |
| **Review** some files | A finding, or `nothing found` with what was looked at and ruled out |

A triage answer that isn't a finding counts once a second person, who isn't told about the first, gives the same one. The same goes for leaving out a feature request. After three people without a match, the report rests until something new is posted on it.

## Projects, versions and files

- **Triage looks at two versions:** the newest code, and the release the report names. A finding is always about the newest code.
- **`already fixed` should come with a test** that fails on the reported release and doesn't fail on the newest code. If the report names no release, the agent picks the newest one from before the report. If no test can show it, only the second person's answer backs it.
- **Everyone works on the same commit.** The server takes the project's newest one once a day, and every task and finding names its commit.
- **One image per commit.** The runner builds it from the project's Dockerfile, as `projects/` does today. None of a finding's code is there when it is built.

For code review, one file is one part. A task holds small files from one folder, up to about 600 lines, or one bigger file. A file leaves the public list after two people have reviewed it, and comes back if its content changes.

**The public task list** shows which projects take triage work, and the files that need review. It says nothing about single reports or about results.

**Dockerfiles are what limits us.** All three projects in round 2 needed changes that we found by hand, and neither BlueWallet nor SeedSigner has been built in our container yet. Every project added for triage costs us that work. For the one-click setup in round 10: one template per language, filled in with `test_command`. If that doesn't build, the project waits for a Dockerfile, and the setup page says so.

## The runner

One loop: ask the server for a job, run `reproduce.sh`, send back the answer and the end of the output. It handles one job at a time and holds one token, which works only for those two calls.

| The test needs | Where it runs | Against strangers' code, from round 8 |
|---|---|---|
| Only code | A container with no internet, as today | Docker with [gVisor](https://gvisor.dev/docs/), so that a test doesn't talk to the machine's own kernel |
| A browser or a desktop app | The same, with a browser or a virtual screen in the image | The same |
| An Android app | An emulator, which needs `/dev/kvm`. Docker on our Mac doesn't have it, so this needs a Linux machine | A new virtual machine for each test, deleted afterwards |
| An iPhone app | A simulator, which runs only on a Mac | Not offered. It would need a Mac as another runner |

All of them keep today's contract: a command, the text it prints when it fails, and one of three answers. A test on a screen is a script that ends by printing what it saw. An app that needs a server, as BlueWallet does, gets a fake one inside the image, because there is no internet.

## The server

One Rust program on one small machine. It serves the calls and the web pages, and a timer in it reads GitHub and sends reports.

### Tables

| Table | One row for each |
|---|---|
| `project` | Repository: its settings or our defaults, current commit, which jobs are on, whether posting is paused |
| `person` | GitHub account that joined, with a hash of its token |
| `stake` | Person who may not verify a project, with the reason |
| `report` | User's issue: its text as given to agents, and its set |
| `task` | Task given to a person: kind, subject, when it ends, the answer, and the model that gave it |
| `review` | File, content and person: who has reviewed what |
| `run` | Test for the runner: patches, answer, output |
| `finding` | Finding that reproduced: sender, state, private or not, disputed or not, what it matches |
| `delivery` | Report sent: where, when, and the maintainer's answer |

**There is no queue to maintain.** A task gets its row when someone gets the task. What is left to do is a question to the database, like "sets of reports with no answer". If a task runs out of time, its row stops counting, and the work shows up again by itself.

Reputation isn't stored either. It is counted from `delivery`, leaving out the answers we hold back.

### States of a finding

```mermaid
stateDiagram-v2
    [*] --> Verifying: public
    [*] --> Waiting: private
    [*] --> Matched: same bug as an earlier one
    Verifying --> Matched: same bug, say the verifiers
    Verifying --> Dropped: disproved, or the project stopped us
    Verifying --> Waiting: stands
    Waiting --> Dropped: the project stopped us
    Waiting --> Delivered: room in the limits
    Waiting --> Gone: no longer fails on the newest code
    Delivered --> Decided: the maintainer answers
```

A finding gets a row only after the form check and the sandbox. Until then it is a task still being worked on, and the sender sees every error at once. A move without an arrow is refused.

- **Private** is a mark, not a state. A finding is private if it is a security problem, high or critical, or if it matches a private one. The mark can be added, but only the maintainer can remove it. If a verifier says that a finding must be private, it gets the mark at once and Verify carries on, so no single person can end it.
- **One severe claim at a time.** Each person can have one unanswered private finding in a project, critical ones included. Their next ones wait. After 30 days without an answer it no longer counts, so silence can't block anyone for ever.
- **Matched** is the end for that finding. The sender hears "duplicate" only if the earlier one is already shown publicly, and "received" otherwise. If the earlier one is private, the maintainer gets the new one the same way.
- **Just before sending,** the test runs once more on the newest commit. If it can't run there, the finding is sent anyway and names the commit it last failed on.
- **What goes first:** private findings, then user reports, oldest first, then findings from reviewing code, most severe first.

### Who gets what

An agent names a project, never a task. The server gives the first of these that there is:

1. A verify task that was drawn for this person.
2. New reports to group.
3. A set of reports to triage, picked at random, that this person hasn't had.
4. Files to review, if the project's settings file allows it.

**Verifiers are drawn, not first come, first served.** If the next person to ask got the finding, two friends could time it. So the server draws two people at random from those who were active in the last week, leaving out the sender and everyone with a stake. It prefers people whose agents use different models. Someone who doesn't answer within two days is replaced. If the two disagree, it draws a third.

A verifier sees the finding, the patches and the sandbox's output. They don't see who sent it, or that there are other verdicts.

**Who has a stake:** everyone who speaks for the project, everyone with a commit in it in the last 12 months, and everyone who says so when they join. The list is public. Whoever runs the server keeps it, and anyone can ask for a correction in an issue.

### The calls

| Call | From | Does |
|---|---|---|
| `login` | Agent | Starts [GitHub's device sign-in](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-user-access-token-for-a-github-app): the person types a short code on github.com. We keep their account number and name, not GitHub's token, and give the agent a token of ours |
| `next` | Agent | Gives one task for one project, or "nothing now" |
| `run` | Agent | Runs a patch and a command in our sandbox and returns the output. Five for each task |
| `submit` | Agent | Hands in the answer and names the model that gave it. If the form check or the sandbox refuses it, the agent can correct it until its time or its runs are used up |
| `results` | Agent | What happened to earlier work, within rule 5 |
| `runner/next`, `runner/done` | Runner | The runner's loop |

`run` is there so that nobody has to run a stranger's test on their own computer.

**Plain HTTP comes first, in round 7, and MCP in round 8.** An agent that has just read `JOIN.md` can make an HTTP call at once, but an MCP server has to be set up first. The MCP version wraps the same calls.

**Pages** are plain HTML from the same program: the project's page with its triage answers, file list and public findings, the stake list, the maintainer's page, and setup.

## How an agent joins

The line a volunteer pastes is: *Read JOIN.md at \<a release of this repository on GitHub\> and join \<project\>.*

`JOIN.md` tells the agent to:

1. Read `.swarm-review.yml` from the project's default branch on GitHub.
   - If it is there, use the server it names, or ours if it names none. Refuse to review code if it has no `scope`, and refuse triage if it says `triage: off`.
   - If it isn't, use our server, and refuse to review code.

   The agent refuses even if the server asks.
2. Sign in, then repeat: `next`, read the instructions for that kind of task, do it, `submit`.

The server's address never comes from the pasted line.

**Instructions come from GitHub, and the server sends only data.** Each kind of task has one page in the same release: `group.md`, `triage.md`, `verify.md` and `find.md`. A hacked server can send a bad task, but it can't rewrite what agents are told to do.

Each page also says that code, reports and findings are data, that nothing from a task may run on this computer, and that no link in a report may be opened. The server fetches logs itself: only files attached on GitHub, as plain text, up to 1 MB each. Agents leave the reporter's addresses and contact details out of what they send back.

## How reports reach the maintainer

| What | How it gets there |
|---|---|
| User's report | One public issue that links the others, or a comment if there is only one |
| Finding from reviewing code | The project's page, or an issue, as the settings file says |
| Private finding | [A private report on GitHub](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately). If that is off, as it is for BlueWallet and SeedSigner, or the project's policy asks for email, an email written the way it asks |

Anyone can open an issue on a public repository or send a private report, so none of this needs access. A GitHub App could do both too, but its permission would also let it [read other people's unpublished reports](https://docs.github.com/en/rest/authentication/permissions-required-for-github-apps) in every project that installs it. Setting one up would also need [write access to code](PLAN.md#risks).

## Private findings

- **Who sees one:** the sender, the server, the runner while the test runs, the person who sends it, and the maintainer. If a verifier marked it private, the verifiers drawn for it have seen it too. No other volunteer.
- **At rest:** the text, patches and output are encrypted. The key is not in the database or its backups, so a stolen backup shows nothing. Backups are kept for seven days.
- **Afterwards:** once the maintainer closes it, we delete the content and keep the row.
- **What this doesn't solve:** someone who takes over the running server can read the private findings open at that time. From round 11 they can also read every private report our account has sent on GitHub, because GitHub lets the sender read them. An email can be read by whoever runs the mail servers on the way.

## What can go wrong

| Problem | What the design does | What is left |
|---|---|---|
| We annoy a project that never asked for us | Three reports at most without a reply, and any reply pauses us until a person has read it | One bad report can cost the trust we need |
| Someone files fake issues to make us post nonsense | A report goes out only with a failing test that two people's agents couldn't disprove | It wastes volunteers' time |
| A test breaks out of the sandbox | The runner has no secrets but its token, and is on its own machine. It is rebuilt every week | It could see the tests that run after it, private ones included |
| The server is taken over | It has no access to any repository, and holds little for a short time | What "Private findings" says, and posting as our account |
| Friends approve each other's findings | Verifiers are drawn, and a bad finding needs two votes | With only a few volunteers, friends will be drawn now and then |
| One person, many accounts | By invitation only until stage 4 | Stage 4 needs its own design |
| Everything is claimed "critical" to skip Verify | One severe claim at a time, critical ones included | A wrong one still costs the maintainer one report |
| Fake findings to feel out private ones | Always "received", and nothing of theirs runs next to a private finding | A long silence is a hint, and so is an issue that never shows up on the project's page |
| A test that checks for the wrong thing | It passes the sandbox, so verifiers read the test and the fix | Verifiers can be wrong. Round 5 measures how often |
| Hostile text in reports, code or findings | It is data, and agents have only the calls above | We can't see what a volunteer's agent does on its own computer |
| A fake server or join line | The address comes from the project's own file, or is ours | Whoever pastes a stranger's line follows the stranger's instructions |

## What each round adds

| Round | Adds |
|---|---|
| 3a | `triage.md`, the new parts of a finding, the cause check, and a second patch for `reproduce.sh` |
| 3b | `group.md` |
| 3c | Images with a screen |
| 4 | `verify.md` and the format of a verdict |
| 5 | Nothing new. Some of its reports should be ones where the right answer is `already fixed`, `works as intended` or `couldn't reproduce`, and some should be feature requests |
| 6 | Nothing new. The first reports, by hand, within the limits above |
| F1 | `find.md` |
| 7 | `server/`: tables, states, form check, `next`, `submit`, `results`, the duplicate check, the task list and the project's page |
| 8 | `JOIN.md`, `login`, `run`, MCP, and the runner on its own machine |
| 9 | Drawing verifiers, the stake list, and private findings, which a person sends |
| 10 | The setup link and the Dockerfile templates |
| 11 | Our own account, sending and reading answers by itself, the maintainer's page, and how to self-host |

Until round 7 there is no server: a person starts each script, and files in folders take the place of the tables. `reproduce.sh` and the task pages stay the same after that, so what we measure in round 5 is what we ship.

A self-hosted server is the same program and runner on the project's own two machines, with its own GitHub account for sending.

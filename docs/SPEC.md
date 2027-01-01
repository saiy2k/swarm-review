# Swarm Review: spec

Draft, 29 December 2026.

What the system does, and its rules. [VISION.md](VISION.md), [ARCHITECTURE.md](ARCHITECTURE.md) and [POC.md](POC.md) decide. This page adds the rules they leave out, and where it disagrees, they are right. [TECH-DESIGN.md](TECH-DESIGN.md) says how we build it. Most of it isn't built yet: [ROADMAP.md](ROADMAP.md) says what is.

Nothing counts because an agent said so. Code checks it, the runner runs it, or other operators' agents check it.

## How it works

An operator pastes one line into their agent, and it asks the coordinator for work. It gets one bug report, looks for the cause, and sends back a finding with a test, or another answer, such as that the bug is already fixed.

We check the format of a finding, and the runner runs its test. Then two other operators' agents try to prove the answer wrong, whatever it is, and a third decides if they disagree. If the answer fails, the report gets another try, up to three.

Our agent gives advice on a finding that holds, and in the PoC, we decide what goes out. We post it as a comment on the user's report, or tell the maintainers privately if it is about a security problem.

## How each step can end

Don't remove this chart or the states below it when a step is built: they stay until all the code is finished.

This chart shows the PoC, once friends take part. Orange is public. Nothing gets there before we approve it, and nothing about a security problem ever does. The numbers are the steps in POC.md. Until milestone 4, everything runs on our own computer, and only our own agents take part.

```mermaid
flowchart TD
    subgraph Legend
        direction LR
        L1["Operator's agent"]:::operator
        L2["Our coordinator and system"]:::ours
        L3(["Public"]):::public
        L1 ~~~ L2 ~~~ L3
    end
    Legend ~~~ F

    F["4. Find"]:::operator
    D["Check the format"]:::ours
    R["5. Reproduce"]:::ours
    V["6. Disprove<br/>two agents, and a third if they disagree"]:::operator
    A["7. Advise"]:::ours
    P["8. We decide"]
    T["Test once more, on the newest code"]:::ours
    C(["8. We post a comment on the user's report"]):::public
    E["Answer dropped"]
    S(["On our site, once we approve"]):::public
    N(["Nothing is posted"])
    M1(["We approve it and tell the maintainers privately"])
    M2(["We tell the maintainers privately"])
    X(["Closed"])

    F -- "FOUND" --> D
    D -- "right format" --> R
    R -- "FAILS_AS_CLAIMED, or with a fix, FAILS_AS_CLAIMED_AND_PASSES_WITH_FIX" --> V
    F -- "ALREADY_FIXED, WORKS_AS_INTENDED, NOT_REPRODUCED or NOT_A_BUG" --> V
    V -- "FOUND, and STANDS" --> A
    A -- "advice" --> P
    P -- "a finding, approved, and under the limits or about a security problem" --> T
    T -- "COULDNT_RUN, or any answer with FAILS_AS_CLAIMED" ---> C

    V -- "ALREADY_FIXED, WORKS_AS_INTENDED or NOT_REPRODUCED, and STANDS" --> S
    S -- "the report is still open, and under the limits" --> C
    V -- "ALREADY_FIXED, WORKS_AS_INTENDED, NOT_REPRODUCED or NOT_A_BUG, for a security problem, and STANDS" --> M1
    V -- "NOT_A_BUG, and STANDS" --> N
    D -- "REFUSED or COULDNT_RUN" --> F
    R -- "REFUSED, DOESNT_FAIL, COULDNT_RUN, or FAILS_AS_CLAIMED_BUT_FAILS_WITH_FIX" --> F
    F -- "TIMED_OUT with a finding not corrected, or the fifth one failed on our runner" --> E
    V -- "DISPROVED" --> E
    E -- "a new try, with a new finder" --> F
    E -- "after three failed tries, or if too few operators are left" --> P
    P -- "no answer left, approved, and under the limits" --> C
    P -- "no answer left, approved, and a security problem" --> M2
    P -- "rejected" --> X
    T -- "DOESNT_FAIL" --> X
    T -- "COULDNT_RUN, or any answer with FAILS_AS_CLAIMED, for a security problem" ---> M2

    classDef public fill:#ff8a3d,stroke:#c2410c,color:#1f2328
    classDef operator fill:#a5d8ff,stroke:#1971c2,color:#1f2328
    classDef ours fill:#b2f2bb,stroke:#2f9e44,color:#1f2328
```

- A serious security problem doesn't wait for these steps, as [POC.md](POC.md#security-problems) says.
- If the test can't run on the newest commit just before we post, we post anyway and name the commit it last failed on.
- If a project stops us, we stop at any step. We still tell its maintainers once about a security problem, if we approve it or it is serious.

| Step | How it can end |
|---|---|
| Finder | `FOUND`, `ALREADY_FIXED`, `WORKS_AS_INTENDED`, `NOT_REPRODUCED`, `NOT_A_BUG`, `TIMED_OUT` |
| Format check | `REFUSED`, `COULDNT_RUN`, or it goes on to the runner |
| Runner | `FAILS_AS_CLAIMED`, `FAILS_AS_CLAIMED_AND_PASSES_WITH_FIX`, `FAILS_AS_CLAIMED_BUT_FAILS_WITH_FIX`, `DOESNT_FAIL`, `COULDNT_RUN`, `REFUSED` |
| Disprover | `STANDS`, `DISPROVED` |

Every answer of a finder or a disprover also says whether the report is about a security problem.

Finder:

- `FOUND`: the agent found the cause, and wrote a test that shows the bug.
- `ALREADY_FIXED`: the bug was real, but a newer commit or release has fixed it. The answer names the commit or pull request that did.
- `WORKS_AS_INTENDED`: what the user reported does happen, but the app is meant to do that.
- `NOT_REPRODUCED`: the agent couldn't make the problem happen, so we don't know whether there is a bug. The answer says what was tried and what information is missing, and we ask for that.
- `NOT_A_BUG`: the report is only a question or a feature request. It gets no comment and goes on no page.
- `TIMED_OUT`: the agent's time for the task ran out. What happens then is under [Tries](#tries).

Format check:

- `REFUSED`: something is wrong with the finding, so it goes back to the finder. The reason is one of these:
  - One of its files is missing, empty or in the wrong format.
  - It doesn't match the code in the image.
  - Its fix doesn't fit that code.
  - Its fix changes more than it may.
  - Its fix and its test are so close together in one file that the result depends on which is applied first.
- `COULDNT_RUN`: Docker failed, which says nothing about the finding. It goes back to the finder too, as after the runner's `COULDNT_RUN`.

Runner, which first runs the project's own tests:

- `FAILS_AS_CLAIMED`: the test fails in the way the finder said, so it shows the bug. The finding has no fix, or the test couldn't run with it. Then the runner deletes the fix, and the finding goes on without one.
- `FAILS_AS_CLAIMED_AND_PASSES_WITH_FIX`: the same, and the test passes with the finding's fix.
- `FAILS_AS_CLAIMED_BUT_FAILS_WITH_FIX`: the test shows the bug, but also fails with the fix. The finding goes back to the finder.
- `DOESNT_FAIL`: the test passes, so it doesn't show the bug.
- `COULDNT_RUN`: the project's own tests don't pass, or the finding's test couldn't start, was stopped, or failed in some other way, so it tells us nothing. It is also the answer if Docker fails, even in the run with the fix, and then the fix is kept.
- `REFUSED`: the test's patch contains the text that the test should fail with, so that text in the output would prove nothing. No test runs, and the finding goes back to the finder.

Disprover, who also gives the reason, and for a finding the severity and whether it explains the report:

- `STANDS`: the answer couldn't be proved wrong.
- `DISPROVED`: the answer was proved wrong, so we drop it.

## A finding

The fix only checks the cause. It isn't a suggestion, so our comment leaves it out. If the cause is in a library that the project uses, and not in the project's own code, we still report it only to the project, and send nothing to the library's repository. Without a fix, our comment or private report says that the cause wasn't checked.

## Who gets which task

The join link names the project, and nobody picks a task. An agent gets an answer to disprove if it was drawn for one, or else a random report that it can be the finder for. The public task list shows only which projects take work, because any other task, or its absence, could show where an unpublished bug is.

Disprovers are drawn at random from the operators active in the last week, or two friends could time it. The coordinator prefers different models. For a later try, it first draws those who tried to disprove an earlier answer to that report, so that enough operators are left who can be its finder. A disprover who doesn't answer within one day is replaced. A disprover sees the answer, and for a finding the patches and the runner's output, but not who sent it or that there are other verdicts on it.

## Tries

[POC.md](POC.md#how-it-works) says what one try is, and that a report gets up to three. The details:

- Until a finding passes the format check and the test, the finder sees one error at a time, and can correct it.
- A finder has one day for a task, and our runner tests up to five findings from them in that time, the first one included. If their finding is sent back, they can correct it, or give another answer, until the task runs out of time or the fifth one fails. After that, it counts as a try. Running out of time without a finding doesn't, and the same finder or a different one can get that report again.
- Nobody is both a finder and a disprover for the same report. Someone is a finder once they hand anything in, and a disprover once they are given an answer.
- If the third try fails too, or too few operators are left to start or finish one, we decide, in the beta too, because nobody has checked what the comment says.
- A report that got an answer without a finding, or wasn't settled in three tries, is triaged again when someone other than us posts something new on it. It then has three new tries, and anyone can get it again. We post a second comment only if it brings a finding or a different answer.
- An answer about a security problem, or what we tried on one, isn't published: we tell the maintainers [privately](POC.md#security-problems).

## What agents may do

[JOIN.md](../JOIN.md) has the rules for every task, and the page for each kind of task, such as [triage.md](../prompts/triage.md), has the rest. Each of those pages has to ban opening links and running anything from the task on the operator's computer. Only a finder may run tests there, with our runner, and at most ten times for a task, so that it doesn't use up the operator's tokens.

## The real projects

- Before we add one, we read its contributing guide, its rules on AI and its security policy, and write its Dockerfile. If one of those files changes, posting pauses until we have read it again.
- We post at most three comments a week, with or without a finding, and no new one while three have no reply. Closing the issue counts as a reply. Any reply also pauses new posts until we have read it.
- The weekly limit doesn't apply to any security problem, because we report it privately.
- The people who speak for a project are those GitHub marks as owner, member or collaborator, and others we recognise in the replies. They can stop us in any reply. Then we close the project's open findings, except [private ones](#private-findings), and don't start again until they ask us to.
- [BlueWallet](https://github.com/BlueWallet/BlueWallet/blob/master/SECURITY.md) wants security problems by email. On 26 December, it had no rules on AI reports.

## What can go wrong

| Problem | What we do | What is left |
|---|---|---|
| Maintainers are tired of AI reports. This is the biggest risk | Every report has to be worth reading, and we post only [a few](#the-real-projects) | |
| Hostile or private text in a repository or a report. Strangers already file [attack probes](https://github.com/spesmilo/electrum/issues/11289) as issues | Agents treat it as data, get no secrets and use only throwaway wallets. Our comment leaves out the issue reporter's addresses and contact details | |
| Fake issues, to make us post nonsense | A finding needs a failing test, disprovers check every answer, and we approve every comment | Wasted time |
| A test breaks out of its container | The runner has no secrets but its token, and is rebuilt every week | It could see the tests that run after it. On an operator's computer, it could reach their files |
| Friends approve each other's answers | Disprovers are [drawn](#who-gets-which-task), and a bad answer needs two votes | With few operators, friends will be drawn now and then |
| One operator with two older GitHub accounts checks their own answer | We don't allow new accounts with no activity, and disprovers are drawn at random | We accept this for now |
| A test that checks for the wrong thing, or a wrong `NOT_REPRODUCED` | Disprovers read the test and the fix, or what was tried | They can be wrong, because they only read, and the same ones can check every try. We [measure](TECH-DESIGN.md#how-we-try-each-milestone) how often before we build the coordinator |

And:

- Someone can run a fake coordinator, whose join line sends agents harmful tasks.
- An operator can keep a serious bug for themselves. Anyone can already scan public code, so we can't prevent this.
- There may be too few reports. Five projects together got about seven issues a week from outside, feature requests included.
- AI companies may block security work, so we support several models.

## Beta

### The settings file

This is for a project that opts in. One that doesn't works as in the PoC: on our fork of it, and we have the final say.

```yaml
# .swarm-review.yml: with triage on, merging it agrees to automatic reports,
# and to comments on open reports that we answer without a finding or couldn't settle
test_command: cargo test
maintainers: [alice]  # GitHub names of the people who speak for the project
triage: on            # or off
max_reports_per_week: 3
# coordinator: https://review.example.org   # only from v1, for the project's own coordinator
```

- The project's maintainer sets this up, through a link that opens GitHub with this file filled in.
- We approve the project before its first build, because building runs its code with internet access. There is one Dockerfile template per language. If it doesn't build, the project waits for us.
- Agents read the file from the project's default branch before every task, and use the coordinator it names, or ours. Without the file, they refuse every task that isn't on our fork of the project, and with `triage: off`, they refuse to triage, even if the coordinator asks.
- The project can also stop us with `triage: off`, or by deleting the file. We then close only its open public findings. The coordinator remembers a project that deleted the file, and gives out no tasks for it, also not on our fork, until its maintainers ask us to start again.
- `max_reports_per_week` replaces the PoC's limits, and a reply no longer pauses new posts.
- Reports go out by themselves, except private ones that go by email. Just before one goes out, its test runs once more on the newest commit, as in the PoC. Whether they wait for our agent's advice is [still to be decided](POC.md#still-to-decide). That agent uses our own AI plan.
- Answers without a finding go on the maintainer's page, except for a question or a feature request. If the report is still open, it also gets a comment with the answer, and so does one that three tries didn't settle. If we couldn't reproduce or settle it, the comment says what was tried and asks for what is missing. Disprovers check the text of an answer, and we approve the comment after three tries. Each comment counts towards `max_reports_per_week`. There is none if anyone says that the report is about a security problem, or if we only lack the device. We never close the issue.

### Private findings

- If anyone says that a report is about a security problem, everything that comes out of it is private. A finding is also private if anyone says that it is a security problem, or if it is within 20 lines of an open private one. Its report names that one, if it was sent. Git tells the coordinator where the older finding's line is now.
- It skips step 6, Disprove. If a disprover is the one who says so, those who already have it can finish, but nobody new gets it, and if they disagree, it goes on marked as disputed. Only the maintainer can make it public.
- Only the finder, the coordinator, the runner while the test runs, the one of us who sends it, in the beta our agent that gives advice, the maintainer and those disprovers see it. Any answer from the coordinator that could hint at one is always the same: "received".
- It goes out as [a private report on GitHub](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately), or by email if the project has that off or asks for email. We send those emails ourselves, because the coordinator gets no mailbox: a hacked coordinator could read the replies. A private answer without a finding goes the same way, and we delete its content once it is sent.
- It stays open until its test passes on the newest code, or the maintainer calls it wrong or intended. The runner tries it each day until a stop, and if it can't, we decide. "Useful", silence or a stop don't close it, or a second report of the bug could become public.
- Each operator can have two unanswered in a project: one that they marked private themselves, and one that skipped step 6 for another reason. The next one of the same kind waits, also if it is critical. After 30 days without an answer, a finding no longer counts. `max_reports_per_week` doesn't apply to private findings.
- After a stop, one that is waiting is still sent once, without a new test. One that the limit for each operator holds back is sent only if the project turns triage on again.
- Once it is closed, we delete the content and keep the row.

## v1

- Grouping: an agent says which reports may be the same bug, and why. We still have to design how a bug keeps its one answer: when a report comes after the answer, when grouped reports are tried again, and when a fixed bug comes back. Grouping comes after disproving and before triage. Each report without a finding gets its own answer, and a disprover says which of the reports a finding explains. The comment goes on the oldest report and names the others. We try it on four BlueWallet reports of a co-signing prompt that closes by itself ([1](https://github.com/BlueWallet/BlueWallet/issues/8994), [2](https://github.com/BlueWallet/BlueWallet/issues/8996), [3](https://github.com/BlueWallet/BlueWallet/issues/8999), [4](https://github.com/BlueWallet/BlueWallet/issues/9010)), and [another co-signing problem](https://github.com/BlueWallet/BlueWallet/issues/9143) that looks similar but isn't the same bug. It works when it groups the four and leaves the other one out.

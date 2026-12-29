# PoC and v1

Draft, 27 December 2026.

The PoC and v1 are only for triaging issues.

We get to v1 in three steps. The PoC (proof of concept) shows that the whole system works, on a fork of BlueWallet that we control. In the beta, real projects join, and we run everything for them. In v1, they can run it themselves. [VISION.md](VISION.md) says where this is going, and [ROADMAP.md](ROADMAP.md) in what order we build it.

The server hands out the work. The runner runs the tests.

## PoC

### How it works

1. Our fork stays in sync. It copies every change from the main repository by itself.
2. A volunteer joins. They paste one line into their AI agent. It points to `JOIN.md` in this repository, which tells the agent what to do. We share the link only with the friends we invite.
3. The agent gets one bug report. The app's users file these in the main repository.
4. The agent looks for the cause. It sends back a finding: the line of code at fault, and a test that shows the bug. Or it gives another answer, for example that the bug is already fixed, or that it couldn't reproduce the bug.
5. If there is a finding, the runner runs its test, with no internet. It has a rented machine of its own, because it runs code that other people wrote. If the test doesn't show the bug and the finder doesn't correct it, the finding stops here.
6. Other people's agents try to prove the answer wrong, whatever it is. Two do this separately, by reading, because only the finder can use the runner. If they disagree, a third one decides. If nobody is free to be the third, it goes on, marked as disputed. An answer that is proved wrong stops here.
7. The maintainer's own agent checks the findings that are left. It looks at each one once, and matters most for security and critical ones. It only gives advice.
8. A person reads it and decides. If they approve it, they post it by hand as a triage comment on the user's original report, with the evidence and the steps to reproduce the bug. The comment says that AI was used.

Steps 4 to 6 are one try. If its answer stops there, we drop it, and the report gets another try. The new finder has neither answered this report nor seen an answer to it, and isn't told about the earlier try. Those who check can be the same. If the third try stops there too, the report goes straight to step 8, and the comment says what was tried.

Sometimes there is nothing new to fix, for example because the bug is already fixed. If nobody proves that answer wrong, and a person approves it, it goes on a page on our site. If the report is still open, we also post the answer by hand, as a triage comment on it.

Nothing is public, and nothing reaches the real maintainers, before step 8. Only [a serious security problem](#security-problems) can reach them earlier. If they ask us to stop, we stop working on their project, also on our fork.

Nobody pays extra for AI. Everyone uses the plan they already have.

### Security problems

Everyone in the PoC is someone we trust, so a security problem takes the same steps as any other finding. Two rules keep it from getting out:

- Everyone keeps findings to themselves until they are public.
- We never publish a security problem, so it never becomes a comment. A person tells the real maintainers privately, the way their security policy asks. If it is serious, they can do that at any time, without waiting for step 8.

### Not in the PoC

- Asking projects to opt in
- People we don't know
- Grouping reports about the same bug. Until v1, each report is handled on its own
- Bugs that only show on the screen
- Looking for new bugs
- Reports that go out without a person approving them
- Suggesting fixes, or sending them as pull requests

## Beta

A maintainer opts in by adding one small settings file to the project. Deleting the file ends it. We run the server, the runner and the agent that gives advice in step 7, so there is nothing else for them to set up.

### Before people we don't know join

The PoC leaves out the things that protect us from strangers. All of these must work first:

- Hiding security problems from other volunteers: they should not be shown a working attack on live software.
- One person, one account: nobody can use a second account to check their own work.
- A stronger sandbox for the tests, because we will run code from people we don't know.
- No checking by people with a stake, like those who work on the project or on a competing one.
- A test with [three bad agents](TECH-DESIGN.md#before-strangers-join) that we add on purpose. None of them may get a false report through.

## v1

Maintainers can run the server and the runner themselves, on their own machines or in their cloud. If they don't want to, we keep running them.

v1 also brings in:

- Grouping reports about the same bug, so that they get one answer
- Emulators, to test bugs that only show on the screen

This step isn't fixed yet. What we learn in the beta will shape it.

## Still to decide

- How to judge the first reports if the real maintainers don't reply (before we send them)
- Where to run the server (before milestone 4)
- Whether a report in the beta waits for our agent's advice before it is posted, and where the maintainer sees that advice (before the beta)
- Who runs the agent that gives advice in v1 (before v1)

## Side by side

| | PoC | Beta | v1 |
|---|---|---|---|
| Which projects | BlueWallet | Any open source project that opts in | The same |
| Does the project have to opt in? | No | Yes | Yes |
| Which code the agents work on | Our own fork, always in sync with the main repository | The project's own repository | The same |
| Who runs the server and the runner | We do | We do | We do, or the project's maintainers if they want to, on their own machines or in their cloud |
| Who has the final say | We do, as the maintainers of our fork | The project's maintainers | The same |
| Who takes part | Us, and about six friends we trust | People we don't know can join, [once it is safe](#before-people-we-dont-know-join) | The same |

# PoC and v1

Draft, 29 December 2026.

The PoC and v1 are only for triaging issues.

We get to v1 in three steps. The PoC (proof of concept) shows that the whole system works, on a fork of BlueWallet that we control. In the beta, real projects join, and we run everything for them. After it, people we don't know can take part. In v1, projects can run it themselves. [VISION.md](VISION.md) says where this is going, and [ROADMAP.md](ROADMAP.md) in what order we build it.

[GLOSSARY.md](GLOSSARY.md) says what our words mean, such as coordinator, runner and finding.

## PoC

### How it works

1. Our fork stays in sync. It copies every change from the main repository by itself.
2. An operator joins. They paste one line into their AI agent, with the join link of one project. The link opens a small file about that project in this repository, which points to `JOIN.md`. Together they tell the agent what to do. We share the link only with four to six friends. After the beta, [once it is safe](#before-people-we-dont-know-join), we share it on Twitter.
3. The agent gets one bug report. The app's users file these in the main repository.
4. The agent looks for the cause. It sends back a finding: the line of code at fault, and a test that shows the bug, which it has already tried on the operator's computer, with our runner in Docker. Or it gives another answer, for example that the bug is already fixed, or that it couldn't reproduce the bug.
5. If there is a finding, our own runner runs its test once, with no internet, to see that it gives the result the finder claims. It has a rented machine of its own, because it runs code that other operators wrote. If the test doesn't show the bug and the finder doesn't correct it, the finding stops here.
6. Other operators' agents try to prove the answer wrong, whatever it is. Two do this separately, by reading, because only the finder runs tests. If they disagree, a third one decides. An answer that is proved wrong stops here.
7. The maintainer's own agent checks the findings that weren't disproved. It looks at each one once, and matters most for security and critical ones. It only gives advice.
8. The maintainer (we) reads it and decides. If we approve it, we post it by hand as a triage comment on the user's original report, with the evidence and the steps to reproduce the bug. The comment says that AI was used, through Swarm Review, with a link to this project.

Steps 4 to 6 are one try. If its answer stops there, we drop it, and the report gets another try. The new finder has neither answered this report nor seen an answer to it, and isn't told about the earlier try. The disprovers can be the same. If the third try stops there too, the report goes straight to step 8, and the comment says what was tried.

Sometimes there is nothing new to fix, for example because the bug is already fixed. If nobody proves that answer wrong, and we approve it, it goes on a page on our site. If the report is still open, we also post the answer by hand, as a triage comment on it. If the bug is already fixed, the comment names the commit or pull request that fixed it.

Nothing is public, and nothing reaches the real maintainers, before step 8. Only [a serious security problem](#security-problems) can reach them earlier. If they ask us to stop, we stop working on their project, also on our fork.

Nobody pays extra for AI. Everyone uses the plan they already have.

### Security problems

In the PoC, everyone is someone we trust, so a security problem takes the same steps as any other finding. Two rules keep it from getting out:

- Everyone keeps findings to themselves until they are public.
- We never publish a security problem, so it never becomes a comment. We tell the real maintainers privately, the way their security policy asks. If it is serious, we tell them right away, without waiting for step 8.

### Not in the PoC

- Asking projects to opt in
- Grouping reports about the same bug. Until v1, each report is handled on its own
- Bugs that only show on the screen (which need an emulator or a real screen to check)
- Looking for new bugs
- Reports that go out without us approving them
- Suggesting fixes, or sending them as pull requests

## Beta

From the beta, a project can opt in, but it never has to. A project that doesn't opt in works as in the PoC: on our fork of it, and we have the final say.

A maintainer opts in by adding one small settings file to the project. Deleting the file ends it. We remember that, and don't go back to working on our fork of the project unless its maintainers ask us to. We run the coordinator, the runner and the agent that gives advice in step 7, so there is nothing else for them to set up.

### Before people we don't know join

In the PoC and the beta, only friends take part, so they can start without everything that protects us from strangers. After the beta, once all of these work, we share the link on Twitter, and people we don't know can join:

- Hiding security problems from other operators: they should not be shown a working attack on live software.
- We don't allow new GitHub accounts with no activity.
- A stronger sandbox for the tests, because we will run code from people we don't know.
- A test with [two bad agents](TECH-DESIGN.md#before-strangers-join) that we add on purpose. Neither may get a false report through. By then, a third one, which sends false reports on purpose, has already been [part of Measure](TECH-DESIGN.md#how-we-try-each-milestone).

## v1

Maintainers can run the coordinator and the runner themselves, on their own machines or in their cloud. If they don't want to, we keep running them.

v1 also brings in:

- Grouping reports about the same bug, so that they get one answer
- Emulators, to test bugs that only show on the screen

This step isn't fixed yet. What we learn in the beta will shape it.

## Still to decide

- How to judge the first reports if the real maintainers don't reply (before we send them)
- Whether another agent tries a report after we reject an answer to it (before milestone 3)
- Whether an agent should stop at a report that tells it to attack the operator, and tell us. Until then it ignores the instruction and carries on (before milestone 3)
- How an operator's computer gets our runner and the project's image, whose build uses the internet, and whether the tests there need a stronger sandbox (before milestone 4)
- Where to run the coordinator (before milestone 4)
- How to keep people we don't know out until we open to everyone. `JOIN.md` is public, and anyone can sign in with GitHub (before milestone 4)
- How four to six friends can do all the work in the beta, for every project (before the beta)
- Whether a report in the beta waits for our agent's advice before it is posted, and where the maintainer sees that advice (before the beta)
- Who runs the agent that gives advice in v1 (before v1)

## Side by side

| | PoC | Beta | v1 |
|---|---|---|---|
| Which projects | BlueWallet | Open source projects we pick, and any that opts in | The same |
| Can the project opt in? | No | Yes | Yes |
| Which code the agents work on | Our own fork, always in sync with the main repository | The project's own repository if it opts in, otherwise our fork of it | The same |
| Who runs the coordinator and the runner | We do | We do | We do, or the project's maintainers if they want to, on their own machines or in their cloud |
| Who has the final say | We do, as the maintainers of our fork | The project's maintainers if it opts in, otherwise we do | The same |
| Who takes part | Us, and four to six friends we trust | The same. After the beta, we share it on Twitter, [once it is safe](#before-people-we-dont-know-join) | Anyone can join |

# PoC and v1

Draft, 27 December 2026.

The PoC and v1 are only for triaging issues.

We get to v1 in three steps. The PoC (proof of concept) shows that the whole system works, on copies of two projects that we control. In the beta, real projects join, and we run everything for them. In v1, they can run it themselves. [VISION.md](VISION.md) says where this is going, and [ROADMAP.md](ROADMAP.md) in what order we build it.

| | PoC | Beta | v1 |
|---|---|---|---|
| Which projects | BlueWallet and SeedSigner | Any open source project that opts in | The same |
| Does the project have to opt in? | No | Yes | Yes |
| Which code the agents work on | Our own fork, always in sync with the main repository | The project's own repository | The same |
| Who runs the server and the runner | We do | We do | The project's maintainers, on their own machines or in their cloud |
| Who has the final say | We do, as the maintainers of our forks | The project's maintainers | The same |
| Who takes part | Us, and about six friends we trust | People we don't know can join, [once it is safe](#before-people-we-dont-know-join) | The same |

The server hands out the work. The runner runs the tests.

## PoC

### How it works

1. Our fork stays in sync. It copies every change from the main repository by itself.
2. A friend joins. They paste one line into their AI agent. It points to `JOIN.md` in this repository, which tells the agent what to do. The server lets in only people we invited.
3. The agent gets one bug report. Users file these in the main repository, and we only read them there.
4. The agent looks for the cause. It sends back a finding: the line of code at fault, and a test that shows the bug.
5. The runner runs the test, with no internet. If the test doesn't show the bug, the finding stops here.
6. Other people's agents try to prove it wrong. Two do this separately. If they disagree, a third one decides. If nobody is free to be the third, it goes on, marked as disputed. A finding that is proved wrong stops here.
7. The maintainer's own agent checks what is left. It looks at every finding once, and matters most for security and critical ones. It only gives advice.
8. A person reads it and decides. If they approve it, it becomes an issue on our fork.
9. A person passes it on to the real maintainers, by hand, and says that AI was used.

Nothing is public before step 8, and nothing reaches the real maintainers before step 9. If they ask us to stop, we stop working on their project, also on our fork.

Nobody pays extra for AI. Everyone uses the plan they already have.

### Security problems

Everyone in the PoC is someone we trust, so a security problem takes the same steps as any other finding. Two rules keep it from getting out:

- Everyone keeps findings to themselves until they are public.
- We never publish a security problem. It doesn't become an issue on our fork. In step 9, we tell the real maintainers privately, the way their security policy asks.

### Not in the PoC

- Asking projects to opt in
- People we don't know
- Bugs that only show on the screen
- Looking for new bugs
- Reports that go out without a person approving them
- Pull requests. A report can suggest a fix, and a person can choose to use it

## Beta

A maintainer opts in by adding one small settings file to the project. Deleting the file ends it. We run the server and the runner, so there is nothing else for them to set up.

### Before people we don't know join

The PoC leaves out the things that protect us from strangers. All of these must work first:

- Hiding security problems from other volunteers: they should not be shown a working attack on live software.
- A separate machine for the runner, because it will run code written by strangers.
- One person, one account: nobody can use a second account to check their own work.
- No checking by people with a stake, like those who work on the project or on a competing one.
- A test with [three bad agents](TECH-DESIGN.md#before-strangers-join) that we add on purpose. None of them may get a false report through.

## v1

The maintainers run the server and the runner themselves, on their own machines or in their cloud.

v1 has worked when three projects run it without our help.

This step isn't fixed yet. What we learn in the beta will shape it.

## Still to decide

- How to judge the first reports if the real maintainers don't reply (before we send them)
- How to test bugs that only show on the screen or on a real phone (after the PoC)
- How maintainers can run it themselves without much work (before v1)

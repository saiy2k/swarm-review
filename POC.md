# Swarm Review: PoC and v1

Draft, 27 December 2026.

We get to v1 in three steps. The **PoC** (proof of concept) shows that the whole system works, on copies of two projects that we control. In the **beta**, real projects join, and we run everything for them. In **v1**, they can run it themselves. [VISION.md](VISION.md) says where this is going.

| | PoC | Beta | v1 |
|---|---|---|---|
| Which projects | BlueWallet and SeedSigner | Any open source project that opts in | The same |
| Does the project have to opt in? | No | Yes | Yes |
| Which code the agents work on | Our own fork, always in sync with the main repository | The project's own repository | The same |
| Who runs the server and the runner | We do | We do | The project's maintainers, on their own machines or in their cloud |
| Who has the final say | We do, as the maintainers of our forks | The project's maintainers | The same |
| Who takes part | Us, and about six friends we trust | People we don't know can join, [once it is safe](#before-people-we-dont-know-join) | The same |

The **server** hands out the work. The **runner** runs the tests.

All three only work on bug reports from users. Finding new bugs comes in v2, and small patches in v3.

## PoC

### How it works

1. **Our fork stays in sync.** It copies every change from the main repository by itself.
2. **A friend joins.** They paste one line into their AI agent. It points to `JOIN.md` in this repository, which tells the agent what to do. The server lets in only people we invited.
3. **The agent gets one bug report.** Users file these in the main repository, and we only read them there.
4. **The agent looks for the cause.** It sends back a finding: the line of code at fault, and a test that shows the bug.
5. **The runner runs the test,** with no internet. If the test doesn't show the bug, the finding stops here.
6. **Other people's agents try to prove it wrong.** Two do this separately. If they disagree, a third one decides. If nobody is free to be the third, it goes on, marked as disputed. A finding that is proved wrong stops here.
7. **The maintainer's own agent checks what is left.** It looks at every finding once, and matters most for security and critical ones. It only gives advice.
8. **A person reads it and decides.** If they approve it, it becomes an issue on our fork.
9. **A person passes it on to the real maintainers,** by hand, and says that AI was used.

Nothing is public before step 8, and nothing reaches the real maintainers before step 9. If they ask us to stop, we stop working on their project, also on our fork.

Nobody pays extra for AI. Everyone uses the plan they already have.

### Security problems

Everyone in the PoC is someone we trust, so a security problem takes the same steps as any other finding. Two rules keep it from getting out:

- **Everyone keeps findings to themselves** until they are public.
- **We never publish a security problem.** It doesn't become an issue on our fork. In step 9, we tell the real maintainers privately, the way their security policy asks.

### Not in the PoC

- Asking projects to opt in
- People we don't know
- Bugs that only show on the screen
- Looking for new bugs
- Reports that go out without a person approving them
- Pull requests. A report can suggest a fix, and a person can choose to use it

### Build order

We build one small piece, try it on a real project, and only then start the next. Rounds 1 to 5 use old bugs that are already fixed, so we know the right answer. [TECH-DESIGN.md](TECH-DESIGN.md#how-we-try-each-round) has the details.

| Round | What we build | State |
|---|---|---|
| **1. Reproduce** | Run a test safely, and say whether it shows the bug | Done |
| **2. Describe** | One fixed form for every finding, and a check that it is filled in correctly | Done |
| **3a. Find** | An agent goes from a user's report to the cause and a test | Started |
| **3b. Group** | Spot reports that may be about the same bug | |
| **3c. On a screen** | Test bugs that only show on the screen | After the PoC |
| **4. Disprove** | Two agents try to prove a finding wrong, and a third settles it if they disagree | |
| **5. Measure** | Run it all on 20 or more old bugs, and count the mistakes | |
| **6. First live reports** | Set up our forks and the maintainer's own agent, and work on today's reports. Nothing goes to the real maintainers yet | |
| **7. Share the work** | The server that hands out the work | |
| **8. Join** | `JOIN.md` and sign-in, so that friends can take part. The server and the runner move to one small rented machine | |
| **9. Check each other** | Friends' agents check each other's findings | |

After round 9, we pass the first reports on to the real maintainers.

### The PoC has worked when

If we miss one of these, we stop and fix it before going on.

- **Round 5:** the agents that check findings cut the false alarms by at least half, and lose at most one real bug.
- **Round 9:** our friends take part from their own computers, and every finding is checked by people who didn't write it.
- **At the end:** we pass at most five reports on to the real maintainers, and they call at least half of them useful.

## Beta

A maintainer opts in by adding one small settings file to the project. Deleting the file ends it. We run the server and the runner, so there is nothing else for them to set up.

### Before people we don't know join

The PoC leaves out the things that protect us from strangers. All of these must work first:

- **Hiding security problems from other volunteers.** They should not be shown a working attack on live software.
- **A separate machine for the runner,** because it will run code written by strangers.
- **One person, one account.** Nobody can use a second account to check their own work.
- **No checking by people with a stake,** like those who work on the project or on a competing one.
- **A test with [three bad agents](TECH-DESIGN.md#before-strangers-join)** that we add on purpose. None of them may get a false report through.

## v1

The maintainers run the server and the runner themselves, on their own machines or in their cloud.

**v1 has worked when** three projects run it without our help.

This step isn't fixed yet. What we learn in the beta will shape it.

## Still to decide

- How to judge the first reports if the real maintainers don't reply (before we send them)
- How to test bugs that only show on the screen or on a real phone (after the PoC)
- How maintainers can run it themselves without much work (before v1)

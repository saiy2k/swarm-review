# Swarm Review: PoC and v1

Draft, 27 December 2026.

The **PoC** (proof of concept) shows that the idea works, on copies of two projects that we control. In **v1**, projects join and run it themselves. [VISION.md](VISION.md) says where this is going.

| | PoC | v1 |
|---|---|---|
| Which projects | BlueWallet and SeedSigner | Any open source project that opts in |
| Does the project have to opt in? | No | Yes |
| Which code the agents work on | Our own fork, always in sync with the main repository | The project's own repository |
| Who runs the server and the runner | We do | The project's maintainers, on their own machines or in their cloud |
| Who has the final say | We do, as the maintainers of our forks | The project's maintainers |
| What the agents do | Work on users' bug reports | The same, and look for new bugs if the project wants that |

The **server** hands out the work. The **runner** is the machine that runs the tests.

## PoC

### How it works

1. **Our fork stays in sync.** It copies every change from the main repository by itself.
2. **A volunteer joins.** They paste one line into their AI agent. It points to `JOIN.md` in this repository, which tells the agent what to do.
3. **The agent gets one bug report.** Users file these in the main repository, and we only read them there.
4. **The agent looks for the cause.** It sends back a finding: the line of code at fault, and a test that shows the bug.
5. **The runner runs the test,** with no internet. If the test doesn't show the bug, the finding stops here.
6. **Other volunteers' agents try to prove it wrong.** Two do this separately. If they disagree, a third one decides.
7. **The maintainer's own agent checks it once more.** It checks every finding, and matters most for security and critical ones. It only gives advice.
8. **A person reads it and decides.** If they approve it, it becomes an issue on our fork.

Nothing is public before step 8. If a report is worth passing on to the main project, a person does that by hand and says that AI was used.

### Security and critical problems

We build nothing special for these in the PoC. Two simple rules keep them from getting out:

- **Once any agent calls a finding a security or critical problem, no other volunteer sees it.** It goes straight to step 7.
- **We never publish one.** The person in step 8 tells the main project privately, the way its security policy asks.

### Not in the PoC

- Asking projects to opt in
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
| **3c. On a screen** | Test bugs that only show on the screen | |
| **4. Disprove** | Two agents try to prove a finding wrong, and a third settles it if they disagree | |
| **5. Measure** | Run it all on 20 or more old bugs, and count the mistakes | |
| **6. First live reports** | Set up our forks and the maintainer's own agent, and work on today's reports | |
| **7. Share the work** | The server that hands out the work | |
| **8. Join** | `JOIN.md` and sign-in, so that other people can take part | |
| **9. Check each other** | Volunteers' agents check each other's findings | |

Round 6 also waits for a reply from Rob Hamilton, who owns [shrincs.review](https://shrincs.review), in case the same thing is already being built there.

### The PoC has worked when

If we miss one of these, we stop and fix it before going on.

- **Round 5:** the agents that check findings cut the false alarms by at least half, and lose at most one real bug.
- **Round 6:** we pass at most five reports on to the main project, and its maintainers call at least half of them useful.
- **Round 9:** five invited people take part, and we add three bad agents on purpose. None of the bad ones gets a false report through.

## v1

- **Projects opt in.** A maintainer adds one small settings file to the project. Deleting the file ends it.
- **Projects run it themselves.** The maintainers run the server and the runner, on their own machines or in their cloud. The runner needs a machine of its own, because it runs code written by strangers.

Two things wait for v1, because a project has to agree to them first: looking for new bugs, and reports that go out without a person sending each one.

**v1 has worked when** three projects run it without our help.

## Still to decide

- How much we may spend on AI (before round 3a goes on)
- How to judge round 6 if the maintainers don't reply (before round 6)
- Where to run our server for free (before round 8)
- How to check a bug that only shows on a real phone or device (before round 9)
- How to handle security problems properly, and how long the setup may take (before v1)

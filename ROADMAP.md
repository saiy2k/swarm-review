# Swarm Review: roadmap

Draft for review, 24 December 2026. No round has started.

We build one small module, try it on a real project, learn from it, then build the next.

[PLAN.md](PLAN.md) says what we are building and why. This page says what we build first.

## Each round

1. **Build** one module that does one job, with one command to run it.
2. **Try it** on a real project, not on an example we made up.
3. **Write down** what broke or surprised us, in the table at the end of this page.
4. **Fix it,** and change the later rounds if we learned something.

The next round starts only when this one works on the real project.

## Two ways to use a real project

| | Replay | Live |
|---|---|---|
| What we run on | Old code, from just before a public bug was fixed | Today's code |
| Which projects | Any open-source project | Only ones whose maintainers said yes |
| Why | We know the right answer, so we can check our own work | It is the real job |
| Used in | Rounds 1 to 5 | Round 6 onwards |

**If a replay finds something new:** old code shares most of its lines with today's code, so an agent may find a bug that is still there. We stop, keep it out of this repository and out of any published results, and a person reports it the way that project's security policy asks.

## The rounds

### Rounds 1 to 6: are the findings any good?

This is stage 1 in PLAN.md. Rounds 1 to 5 need nobody's permission, so they can run while the stage 0 messages wait for replies.

| Round | Module | Real project to try it on | It works when |
|---|---|---|---|
| **1. Reproduce** | Runs one test in a container and gives one of three answers: fails as claimed, doesn't fail, or couldn't run | Replay [rust-payjoin #1999](https://github.com/payjoin/rust-payjoin/pull/1999), a crash on short web addresses. The fix changes one line | It says "fails as claimed" before the fix and "doesn't fail" after it. A test that doesn't compile gets "couldn't run". One that never ends, or tries to reach the internet, is stopped |
| **2. Describe** | The format of a finding, and the form check | Replay five fixed bugs from at least three projects, written up by hand | All five fit the format without changing it, and a wrong file, line or missing test is refused |
| **3. Find** | Gives one small task to one agent and saves what it returns | Replay [rust-payjoin #2047](https://github.com/payjoin/rust-payjoin/pull/2047), where a receiver could lose funds | The agent's finding goes through rounds 1 and 2 with no hand editing. Finding the known bug is a bonus here |
| **4. Disprove** | Two separate agents try to disprove a finding | Ten findings from the projects above: five true, and five false ones we write | Both verdicts are saved, neither agent saw the other's, and we can count how many were right |
| **5. Measure** | Runs everything on 20 or more fixed bugs and compares the four systems in PLAN.md | Replay several projects | The verifier bar in PLAN.md is met. **Gate** |
| **6. First live project** | No new module. One full run, by hand | cryobrick, or whichever project says yes first | The maintainer calls at least half of the reports useful. **Gate** |

In rounds 3 to 5 the agents can't browse the web or see later git history, or they could look up the fix. The bugs must also have been fixed after the model's training cutoff. #2047 was merged on 17 November 2026.

**Needed first:** Docker and a Rust toolchain before round 1, and a spending cap for AI use before round 3.

### Rounds 7 to 11: open it to other people

These are stages 2 and 3 in PLAN.md. They are rough, and rounds 1 to 6 will change them.

| Round | Module | How we try it | It works when |
|---|---|---|---|
| **7. Share the work** | The task server | Two of our own agents work through one queue for the live project | No task is done twice, and an abandoned one comes back |
| **8. Join** | Sign-in and the one-line invitation, with the sandbox on its own machine | One person we know joins from their own computer | They finish a task without asking us anything |
| **9. Check each other** | Verifying by volunteers, and private reports | Three to five invited people, plus two bad agents we plant | No false report gets through and nothing private leaks. **Gate** |
| **10. One click** | The setup page | A maintainer who has never seen it | They are live in under 10 minutes without help |
| **11. Run by itself** | Automatic reports, one-word answers and public pages | Three projects, at least one public | All three run without us touching the server. **Gate** |

## Not decided: paying finders in bitcoin

Payments are not in the plan. [PLAN.md](PLAN.md) says "No prizes. They reward volume".

There is a fair case for them: volunteers spend their own money on AI, and the maintainer gets the benefit. If we add them, the smallest version that fits is a tip:

- A volunteer can add a Lightning address to their profile.
- When a maintainer answers "useful", they see that address and can pay the volunteer directly.
- We never hold or move the money, and nothing is promised in advance.

This rewards one useful report, not many weak ones. It would come after round 9, because it needs reports that maintainers already trust.

## What each round taught us

| Round | Project | What we learned | What we changed |
|---|---|---|---|
| Before 1 | rust-payjoin (read, not run) | The tests that came with #2047 use an error name that the fix added, so they can't compile on the old code | "Couldn't run" is its own answer, and never counts as reproducing a bug |
| Before 1 | rust-payjoin (read, not run) | Its tests sit inside the source files, not in separate ones | A finding carries its test as a patch, not as a new file |
| Before 1 | rust-payjoin (read, not run) | Its shared test tools are set up to download a Bitcoin node | Confirms that the sandbox needs internet while preparing, before it is switched off |

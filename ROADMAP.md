# Swarm Review: roadmap

Draft for review, 24 December 2026. No round has started.

We build one small module, try it on a real project, learn from it, then build the next. **[cryobrick](https://github.com/cryobrick/compass) is the first project**, from round 1.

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
| What we run on | Old code from just before a public bug was fixed, or a private copy with a bug we plant | Today's code |
| Which projects | Any open-source project, except in round 3 (explained below) | Only ones whose maintainers said yes |
| Why | We know the right answer, so we can check our own work | It is the real job |
| Used in | Rounds 1 to 5 | Round 6 onwards |

**If a replay finds something new:** old code shares most of its lines with today's code, so an agent may find a bug that is still there. We stop, keep it out of this repository and out of any published results, and a person reports it the way that project's security policy asks.

## The rounds

### Rounds 1 to 6: are the findings any good?

This is stage 1 in PLAN.md. Rounds 1 and 2 need nobody's permission, because no agent is looking for bugs yet.

**Round 3 needs a yes from cryobrick's maintainers.** Their app is small and changes slowly, so a copy with one planted bug is nearly the same as today's code. Letting agents loose on it is close to a real review, and we only review projects that opted in.

| Round | Module | Real project to try it on | It works when |
|---|---|---|---|
| **1. Reproduce** | Runs one test in a container and gives one of three answers: fails as claimed, doesn't fail, or couldn't run | Replay cryobrick's [extra comma](https://github.com/cryobrick/compass/commit/089235e), which stopped the app from starting on real phones. The fix came with its own check | It says "fails as claimed" before the fix and "doesn't fail" after it. A broken test gets "couldn't run". One that never ends, or tries to reach the internet, is stopped |
| **2. Describe** | The format of a finding, and the form check | Replay cryobrick's [PSBT import bug](https://github.com/cryobrick/compass/commit/da66b5e), and write the first test for it. Then four more fixed bugs, from at least two other projects | All five fit the format without changing it, and a wrong file, line or missing test is refused |
| **3. Find** | Gives one small task to one agent and saves what it returns | A private copy of cryobrick with a bug we plant in it | The agent's finding goes through rounds 1 and 2 with no hand editing. Finding the planted bug is a bonus here |
| **4. Disprove** | Two separate agents try to disprove a finding | Ten cryobrick findings: five true, and five false ones we write | Both verdicts are saved, neither agent saw the other's, and we can count how many were right |
| **5. Measure** | Runs everything on 20 or more bugs, fixed or planted, and compares the four systems in PLAN.md | cryobrick, then several other projects such as rust-payjoin | The verifier bar in PLAN.md is met. **Gate** |
| **6. First live project** | No new module. One full run, by hand | cryobrick, today's code | Its maintainers call at least half of the reports useful. **Gate** |

In rounds 3 to 5 the agents can't browse the web or see later git history, or they could look up the fix. A bug must also be planted by us, or fixed after the model's training cutoff. cryobrick's public fixes are from July and August 2026, so a recent model may already know them. That is why round 3 uses a planted one.

**Needed first:** Docker and a Rust toolchain before round 1. A yes from cryobrick and a spending cap for AI use before round 3.

### Rounds 7 to 11: open it to other people

These are stages 2 and 3 in PLAN.md. They are rough, and rounds 1 to 6 will change them.

| Round | Module | How we try it | It works when |
|---|---|---|---|
| **7. Share the work** | The task server, and a public list of open tasks | Two of our own agents work through one queue for the live project | No task is done twice, and an abandoned one comes back. For a private project, the list gives no hint that a finding exists |
| **8. Join** | Sign-in and the one-line invitation, with the sandbox on its own machine | One person we know joins from their own computer | They finish a task without asking us anything |
| **9. Check each other** | Verifying by volunteers, and private reports | Three to five invited people, plus two bad agents we plant | No false report gets through and nothing private leaks. **Gate** |
| **10. One click** | The setup page | A maintainer who has never seen it | They are live in under 10 minutes without help |
| **11. Run by itself** | Automatic reports, one-word answers and public pages. Public projects pick GitHub issues or the review page | Three projects, at least one public and using issues | All three run without us touching the server, and nothing from a private project reaches an issue. **Gate** |

## Prizes are up to the maintainer

Each maintainer decides whether to offer prizes, how much, and for what. Swarm Review has no rule for or against them.

How a project announces and pays a prize isn't designed yet. The simplest start is for the maintainer to pay the finder directly, so we never hold any money.

## What each round taught us

| Round | Project | What we learned | What we changed |
|---|---|---|---|
| Before 1 | cryobrick (read, not run) | It has no test suite, but the comma fix came with a script that checks every file | A "test" is any command that passes or fails, not only a test suite |
| Before 1 | cryobrick (read, not run) | The comma never caused trouble on a computer, only in the phone's old browser | A test must match the device the app really runs on |
| Before 1 | cryobrick (read, not run) | The blank screen was first blamed on slow loading. The comma turned out to be the root cause | A believable explanation isn't proof. Every finding needs a failing test |
| Before 1 | cryobrick and rust-payjoin (read, not run) | Some fixes add something new, like a function or an error name, and a test that uses it can't run on the old code | "Couldn't run" is its own answer, and never counts as reproducing a bug |
| Before 1 | rust-payjoin (read, not run) | Its tests sit inside the source files, not in separate ones | A finding carries its test as a patch, not as a new file |
| Before 1 | rust-payjoin (read, not run) | Its shared test tools are set up to download a Bitcoin node | The sandbox needs internet while preparing, before it is switched off |

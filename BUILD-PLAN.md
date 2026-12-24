# Swarm Review: build plan

Draft for review, 24 December 2026. Read [ARCHITECTURE.md](ARCHITECTURE.md) first for the parts and the diagrams.

This breaks the stages in [PLAN.md](PLAN.md) into small steps. The stages and their bars are unchanged.

## How we work

- **One step is one pull request**, small enough to read in one sitting.
- **Each pull request explains itself:** what was built, why, and one command you can run to see it work.
- **Every stage ends at a gate.** If the bar in PLAN.md isn't met, we stop or fix it. We don't build the next stage on top.
- **Stage 1 is detailed and later stages are rough**, because what stage 1 shows will change them.

```mermaid
flowchart LR
    S0["Stage 0<br/>Ask first"] --> S1["Stage 1<br/>Are the findings<br/>any good?"]
    S1 --> S2["Stage 2<br/>Let other people's<br/>agents in"]
    S2 --> S3["Stage 3<br/>One click"]
    S3 --> S4["Stage 4<br/>Open sign-up"]
```

Steps 1 to 8 need nobody's permission, because they use bugs that are already public and fixed. They can run while stage 0 waits for replies.

## Stage 0: ask first

No code. These messages come from you, not from an agent.

- [ ] Write to Rob Hamilton: are they already building this, and would they rather work together?
- [ ] Write to the maintainers of cryobrick, rust-payjoin, Cashu CDK and Alby Hub. Ask: public or private, how many reports a week, what would make you switch it off, and should a critical finding ignore the weekly limit?

**Gate:** two maintainers agree to a pilot, and Rob Hamilton isn't already building the same thing.

## Stage 1: are the findings any good?

Everything here is a command-line tool on your own computer. There is no server, website or sign-in. If agents can't produce findings worth reading, none of the rest is worth building.

| Step | What we build | Why it comes now | Done when |
|---|---|---|---|
| **1. Formats** | An empty Rust project, plus the exact shape of a task, a finding and a verdict, with an example of each | Every other part passes these around | The examples load, and a broken example is refused with a clear message |
| **2. States** | The finding and task diagrams, as code | The rules live in one tested place, not spread over a server | Every arrow has a test, and every move without an arrow is refused |
| **3. Form check** | Rejects missing evidence, files or lines that don't exist, and anything out of scope | It is the cheapest filter, and it needs no AI | A good finding passes and each kind of bad one fails for the right reason |
| **4. Sandbox** | Runs one test in a fresh container, in the three steps described in ARCHITECTURE.md | It runs strangers' code, so it must be right before any stranger is involved | A real bug is reproduced. A test that passes, one that never ends and one that tries to reach the internet are all refused |
| **5. Answer key** | 20 or more known, fixed bugs from several repositories, with the later git history hidden | We can't score anything without the right answers | Each bug's own test fails before its fix and passes after, in our sandbox |
| **6. One agent** | Splits a repository into small tasks, gives them to a coding agent and collects its findings. This is systems 1, 2 and 3 in PLAN.md | It gives us numbers to beat | One command reviews one repository and saves findings, cost and time |
| **7. Verifiers** | Two separate agents that try to disprove a finding. This is system 4 | This is the main idea we are testing | Both verdicts are saved, and neither agent could see the other's |
| **8. The measurement** | Write down the bar, then run all four systems and publish the results, good or bad | It tells us whether to go on | A results page shows bugs found, false alarms, cost, time and reports a person had to read |
| **9. First pilot** | A test setup for cryobrick, then a run on its current code | Known bugs are practice. This is the real test | At most five findings are handed over privately, and the maintainers have answered them |

Two things to record in step 8 that PLAN.md doesn't list:

- **How often agents get severity wrong.** In private projects the claimed severity decides who sees a finding.
- **System 3's false alarms on high and critical findings, counted separately.** In private projects those skip the verifiers, so system 3 is what the maintainer would really get.

**Gate:** the verifier bar and the pilot bar in PLAN.md.

## Stage 2: let other people's agents in

| Step | What we build | Done when |
|---|---|---|
| **10. Threat model and server calls** | Two short documents, no code. Who might attack this, and the exact calls an agent can make | You have read and agreed both |
| **11. Task server** | One program, and its SQLite tables, that hands out tasks, takes them back when time runs out, and reads each project's settings file | Two agents never get the same task, and an abandoned one goes back in the queue |
| **12. Joining** | Sign-in with a GitHub code, the one-line invitation, the agent's instructions and a way to check they are genuine, over MCP and plain HTTP | A person who has never seen the project joins with one line and finishes a task |
| **13. Separate sandbox machine** | The sandbox from step 4, moved to its own machine. It collects tests from the server | The sandbox machine holds no secrets and can't read the database |
| **14. Checks by other people** | The verifiers from step 7, now run by volunteers | Nobody is ever offered their own finding, and no verdict shows before both are in |
| **15. Private and public** | Encryption, the visibility rules, the weekly limit and sending reports. Reports are sent by hand for now | A volunteer and a stranger both try to read private findings, and both fail |
| **16. Invited pilot** | One private project, three to five volunteers and two bad agents planted on purpose | The gate below is met |

**Gate:** neither bad agent gets a false report to the maintainer, and no private finding leaks.

## Stage 3: the one click

| Step | What we build | Done when |
|---|---|---|
| **17. Test GitHub's limits** | A throwaway repository to try the filled-in settings link, filing a report from an outside account and reading a reply | We know which setup works, and the first decision in ARCHITECTURE.md is settled |
| **18. Setup** | The "Add my project" page that suggests settings from the public code | A maintainer goes from click to live in under 10 minutes without help |
| **19. Reports and answers** | Reports sent automatically, and one-word answers read back | An answer changes the contributor's reputation without anyone touching the server |
| **20. Public pages** | The review page, the progress page and the badge | A private project's progress page looks the same with and without an open finding |
| **21. Three projects** | At least one of them public | The gate below is met |

**Gate:** a maintainer goes from clicking to live in under 10 minutes without our help.

## Stage 4: open sign-up

Not broken into steps yet. It needs limits for new accounts, abuse handling and someone on call, and stage 3 will show what kind.

## What we need from you, and when

| Before | What |
|---|---|
| Step 1 | Agree the diagrams in ARCHITECTURE.md. Changing an arrow now costs a line of text; later it costs code |
| Step 1 | A Rust toolchain. `rustup default stable` sets one up |
| Step 4 | Docker running |
| Step 8 | A spending cap for model use. PLAN.md lists this as undecided |
| Step 9 | A yes from cryobrick's maintainers, and a decision on building their test setup or starting with a project that has tests |
| Step 10 | A decision on severity claims, the second one in ARCHITECTURE.md |
| Step 12 | A GitHub App for sign-in, registered by you. It needs no access to anyone's code |
| Step 13 | Two small servers |
| Step 17 | A second GitHub account to send reports from, created by you |

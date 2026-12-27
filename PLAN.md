# Swarm Review: project plan

**Many agents check. You decide.** One-click agent review for Bitcoin projects.

Draft, 27 December 2026.

## Goal

BlueWallet, Blockstream wallet, Bull Bitcoin wallet, Alby and 100 other projects can each get their users' bug reports triaged by default, and their code reviewed with a single click. Volunteers point their own AI agents at a project, other people's agents check what they find, and the maintainer has the final say.

## Two jobs

| | Triage | Find |
|---|---|---|
| Starts from | Bug reports its users already filed | The project's code |
| What agents do | Guess which reports are the same bug, find the cause, and write a failing test | Look for a new bug in one part of the code |
| What the maintainer gets | One report for all the linked issues: the environment, the steps, a failing test and the cause | A finding with a failing test |
| Needs the maintainers' yes | No | Yes |

A user's report is just another input to Find. After that, both jobs take the same path.

**Decided 26 December:**

- **Triage is the main job,** and is built first.
- **Triage starts by default, without asking the project,** because the issues are already public. We follow the project's own rules on AI, and stop if a maintainer asks us to.
- **A project without a settings file gets at most three reports a week,** and no new public one while three have no reply.
- **A critical private finding doesn't wait for a weekly limit,** also not for `max_reports_per_week`.
- **If a project stops us,** a waiting private finding is still sent once, privately, unless the [limit for each person](#risks) holds it back. The stop holds until the project turns triage on again.

**Decided 27 December: a person sends everything that goes to a project that hasn't agreed to automatic reports,** also after round 11 starts them. A project agrees by merging a settings file with triage or code review on, and the setup page says so. The agreement ends when the file is deleted or turns both off. The rule isn't about our own site, which shows public results without a person approving them.

## What "decentralized" means here

- Anyone can take part with any agent and any model, and no agent is trusted by default.
- Nobody checks their own work, and nobody chooses what they verify. The server assigns it, so friends can't arrange to approve each other's findings.
- People with a stake don't verify: anyone who works on the project, is paid by it, or works on a competing one. They can still send findings. The list is public, and anyone can ask to correct it.
- One server hands out a project's tasks, so this is not a peer-to-peer network.

## Public or private: each project chooses

**Decided 24 December: each project picks public or private, and private is the default.** A public finding in a live wallet is a set of instructions for thieves. shrincs.review can publish everything because SHRINCS is a draft, and even it has [paused unsolicited findings](https://shrincs.review/status/) about other libraries since 17 December.

**Decided 26 December: public projects come first.** The private setting, and how triage works with it, are for later. Until then every project is a public one.

| | Private (default, later) | Public (first) |
|---|---|---|
| Ordinary findings | Only the maintainer and the assigned verifiers see them | Everyone sees them, once they have passed Verify |
| Security problems, and high or critical findings from reviewing code | Private: from the sandbox straight to the maintainer | The same |
| What the public sees | How much was reviewed and by whom | The same, and every public finding |
| After a fix | The maintainer chooses whether to publish | Already public. For private findings, the maintainer chooses |

- **Going public takes a change to the settings file.** The setup page explains what it exposes, and we warn the maintainer privately if private findings are still open.
- **Privacy belongs to the finding, not the project.** An older private finding stays private until the maintainer publishes it, and never becomes a GitHub issue.
- **A private finding stays open until its bug is gone from the newest code,** or the maintainer calls it wrong or intended (decided 26 December). Until then, a second report of the same bug becomes private too.
- **Nothing we say gives a private finding away.** That covers replies to other senders, changes in reputation, and prizes. No winner and no amount is named until the finding itself is public.

## Our server or your own

**Decided 25 December: the one-click setup, on the server we run, stays the default. A project can also self-host,** so that its findings stay in its own database. It needs two machines, because the sandbox runs strangers' code.

A self-hosted server counts only if the project's merged `.swarm-review.yml` names it. A volunteer's agent checks that file before it takes a task from any server. Nobody outside can check that a self-hosted server follows the rules, so we label its figures "self-hosted".

## What shrincs.review shows

Figures from its site, API and [public repository](https://github.com/shrincsnet/shrincs.review) on 24 December, two weeks after it was created.

| What happened | What we do |
|---|---|
| 923 contributors joined through one line pasted into an agent | Copy this. It is the best idea in the project |
| 9,742 findings, 4,804 accepted | Limit what reaches a maintainer. No small team can read this many |
| 38 high-severity claims were waiting for a person | People are the bottleneck. Design around their time |
| About 181,000 pull requests, and a custom merge system to cope | Don't use pull requests as the database |
| Automatic review was paused by its monthly budget cap ($1,000 for model use) | Contributors pay for their own agents, and our server makes no model calls |
| 0.10 BTC in weekly prizes | Each project decides whether to offer prizes, and pays them itself |
| Other repositories are added by hand-written [campaign files](https://github.com/shrincsnet/shrincs.review/tree/main/campaigns) | Generate this file for the maintainer. This is the "one click" |

The code is MIT licensed, so parts can be reused with credit. Don't fork it: it is built around SHRINCS and runs on a large AWS setup.

## Who else is doing this

| Project | How it differs |
|---|---|
| **shrincs.review** | Public findings, one subject. It already reviews a few outside repositories, so it could become this |
| **Bitcoin Red Team** | A central team that [scanned 501 projects and reported 7,958 findings, 24.7% of them reproduced](https://parameter.io/ai-powered-security-audit-uncovers-nearly-8000-potential-flaws-in-bitcoin-ecosystem/). Projects did not opt in. It [plans to open-source its tool](https://www.opensourceforu.com/2026/08/bitcoin-red-team-to-open-source-ai-security-harness-after-major-audit/) |
| **Metabase's Repro-Bot** | [One agent that reproduces a reported issue](https://metabase.com/blog/reprobot-github-issue-triage-agent) and writes a failing test. Built for one company's app, and nobody else's agent checks it |
| **OpenAI's Patch the Planet** and similar | [Company-run, with engineers checking findings](https://www.eweek.com/news/openai-patch-the-planet-open-source-security/). Not open to volunteers |

**Rob Hamilton owns shrincs.review and co-leads the Bitcoin Red Team.** They are the person most likely to build this, and the best possible partner, so ask them first. If they are already working on it, contributing there beats competing.

**What would be ours:** one click for any project, on the maintainer's terms, with reports that have been reproduced.

## How it works

[FLOW.md](FLOW.md) shows the path as a picture, and [ARCHITECTURE.md](ARCHITECTURE.md) has the details.

**For the maintainer**

Triage of public issues needs no setup. To get the code reviewed too:

1. Choose a repository on our setup page.
2. The page opens GitHub with a settings file already filled in, and shows a badge for the README.
3. Merging the file turns code reviews on, agrees to automatic reports, and puts the project's consent on record. Deleting it turns code reviews and automatic reports off.

**Decided 26 December: a person approves each new project before its first build,** because building it runs the project's own code with internet access.

**Decided 26 December: setup is a link, not a GitHub App.** An app would need [permission to push code](https://docs.github.com/en/rest/authentication/permissions-required-for-github-apps), so whoever hacked our server could push to every wallet that installed it.

```yaml
# .swarm-review.yml: with triage or code review on, merging it agrees to automatic reports
scope: [src/]         # what to review. Without it, the file is only about triage
out_of_scope: [tests/, examples/]
test_command: cargo test
maintainers: [alice]  # GitHub names of the people who speak for the project
triage: on            # or off
visibility: public    # private comes later
report_to: page       # the default, or issues. Not for private findings or triage reports
max_reports_per_week: 3
minimum_severity: medium   # not for triage
# server: https://review.example.org   # only for self-hosting
```

**For the volunteer**

1. Copy one line from the project's page into a coding agent, and sign in with GitHub.
2. The agent gets one small task for a limited time: group users' reports, work on one of them, look for a new bug, or try to disprove someone else's finding.
3. It returns a finding with a failing test, or says what it checked and why there is none.

**For a finding**

1. **Check the form.** Code rejects missing evidence, wrong line numbers, and findings that don't say what the failure looks like.
2. **Reproduce.** The test runs in a sandbox with no secrets and no internet. The project's own dependencies are downloaded first, with none of the finding's code there, and its own tests must pass. If the finding's test doesn't fail as claimed, it stops here and the sender is told.
3. **Verify.** Two agents run by other people separately try to disprove it, and neither sees the other's verdict. If they disagree, a third breaks the tie. If nobody else is available, it goes on marked as disputed.
4. **Deliver.** The maintainer gets it, up to their weekly limit. Only a critical private finding doesn't wait for that. Private findings go first, then users' reports, then findings from reviewing code. Public findings go to GitHub issues or our review page, as the maintainer chose. Private ones go through GitHub's private vulnerability reporting, or by email if the project has that off or its policy asks for email.
5. **Decide.** The maintainer marks it useful, already known, intended or wrong. That sets the contributor's reputation.

**Private findings skip step 3,** because volunteers should not be shown a working attack on live software. The maintainer is the independent check.

**For a user's report**

1. **Group.** An agent guesses which reports are the same bug. They are linked only once the finding has passed Verify, because a wrong link hides a real bug. Feature requests and questions are left out, once a second person agrees.
2. **Find.** An agent returns a finding with two things:
   - **The cause:** a file and line, and the change that introduced the bug if it can be found. The finding can bring a fix as a patch, but only one that changes at most three lines. It must make the failing test pass, which checks the cause. The cause can be in another repository. Without a fix, or if the patch can't reach that code, the report says the cause wasn't checked.
   - **A failing test.** The first choice is a small test that calls the code behind the button with the same input. If only the screen shows the bug, a script opens the app and clicks through it. iPhone apps are not covered yet, because their simulator needs a Mac.

   There are three other answers: already fixed, which names the fix, works as intended, or couldn't reproduce, which lists what was tried and what to ask the reporter. Each counts only when a second person gets the same one. It goes to the maintainer's page, within the weekly limit, or to the project's public page on our site if there is no settings file. Nothing is posted on the issue unless the maintainer says so.
3. **Take the same path** as any other finding. The report is one public issue that links the original ones, or a comment if there is only one. Until round 11, a person posts it from their own GitHub account and says that AI was used. Then a separate Swarm Review account takes over. If the project hasn't agreed to automatic reports, a person still does the posting, from the Swarm Review account.

**Security problems leave this path.** The steps, the test and the cause become a private finding, and nothing public mentions it. The other three answers go to the maintainer privately too, because users may still run a release with the problem (decided 26 December). The project's own security policy says what counts as one.

**The public task list must not leak.** It shows only which projects take triage work, and which parts of the code need review. Any other task, or its absence, could show where a private bug is, so the server gives those directly to an agent that asks for work.

**One "nothing found" is not enough.** A part of the code leaves the list only after two different people have reviewed it. A review counts whatever its result was, so the list can't show which reviews found something.

**No automatic pull requests.** Bitcoin Core, BDK and rust-payjoin all say pull requests must not be opened or driven by autonomous agents, and rust-bitcoin and Floresta don't accept contributions from AI agents. A report can include the failing test and a suggested patch, and a person can choose to submit them.

## Which project first

### For triage: BlueWallet and SeedSigner

**Decided 26 December.** We start without asking them. The counts are bug reports from outside the project between 26 June and 26 December, sorted by script, so they are approximate.

| Project | Reports | Without numbered steps | Why | Watch out for |
|---|---|---|---|---|
| [BlueWallet](https://github.com/BlueWallet/BlueWallet) | 32 | 20 | TypeScript. Four people reported one bug within a week | Some bugs need an Android emulator, and the ones that show only on iPhones are out for now |
| [SeedSigner](https://github.com/SeedSigner/seedsigner) | 24 | 16 | Python. Its tests run without the device | Some bugs, like ones with the buttons or the camera, may need the device |

Both have GitHub's private reporting off, so security problems go by email. Together they had 49 issues from outside with no reply on 26 December, 24 of them bug reports, and about 17 of those could be reproduced with a small code test. [The full list](https://github.com/saiy2k/swarm-review/pull/11#issuecomment-8089266805) is our own reading, and we ran nothing.

### For finding: cryobrick

[cryobrick/compass](https://github.com/cryobrick/compass) is an air-gapped Bitcoin wallet for KaiOS feature phones, in JavaScript. It is small, and private reporting is on. It has [no automated tests](https://github.com/cryobrick/compass/blob/HEAD/CONTRIBUTING.md), so we build a small test setup for it as we go.

Other early candidates:

| Project | Why | Watch out for |
|---|---|---|
| rust-payjoin | Rust, small, private reporting is on, already asks contributors to run an AI review | No agent-driven pull requests |
| Cashu CDK | Rust, private reporting is on, has agent instructions | Handles real money, so it may want the private setting |
| Alby Hub | Private reporting is on, has agent instructions | Written in Go |
| [bisq-mobile](https://github.com/bisq-network/bisq-mobile) | Kotlin, private reporting is on, many tests. Its maintainer welcomed [a bug found by an agent](https://github.com/bisq-network/bisq-mobile/issues/2098) | Bisq has [paused routine review](https://bisq.network/blog/open-source-development-in-the-age-of-ai/) of new contributors' pull requests |

Researching a top 10 of target projects is still to do.

## Stages

Each stage has a bar. If it isn't met, stop there. [ROADMAP.md](ROADMAP.md) splits the stages into rounds.

### Stage 0: ask first

Write to Rob Hamilton, and to the maintainers of cryobrick, rust-payjoin, Cashu CDK and Alby Hub for finding. Ask whether they would choose public or private, how many reports a week they would read, and what would make them switch it off. Triage needs no yes.

**Bar:** Rob Hamilton isn't already building the same thing. For finding, two maintainers also agree to a pilot.

Rounds 1 to 5 can run while we wait, because they replay bugs that are already public and fixed, and we post nothing.

### Stage 1: prove the findings are good

No website and no app. Triage goes first. Run the pipeline by script on users' reports of 20 or more different bugs that are already public and fixed, from any open-source project. Compare:

1. One agent
2. One agent with the same budget as system 4
3. One agent plus the sandbox test
4. The full pipeline with verifiers

Rules for a fair test:

- The fixes are the answer key. Use bugs fixed after the model's training cutoff, and hide the later git history.
- A person checks any finding outside the answer key before it counts as a false alarm. It may be a real bug.
- Try a different model for one of the verifiers. Two agents on the same model share blind spots.
- Record bugs found, false alarms, cost, time, how many reports a person had to read, and how often a finding was wrong about its severity or about being a security problem.
- Plant a few prompt-injection attempts in users' reports, and in the code.

Then run it on open reports from BlueWallet or SeedSigner, and hand over at most five reports.

Once the verifiers have met their bar, do the same for finding, only in repositories whose maintainers said yes: 20 or more bugs, fixed or planted by us, then a live run on cryobrick with at most five findings.

**Decided 27 December: a finding or answer that other people's agents haven't checked says so,** wherever we send or publish it. That is all of them until their job reaches round 9, and the private findings that skip Verify after that.

**Draft bar for the verifiers, to be fixed before any run:** system 4 gives at most half the false alarms of system 3, and misses no more than one bug that system 3 finds. System 4 should also beat system 2, or the gain may only come from spending more. If the verifiers miss their bar, improve them before going on.

**Bar for the pilot:** the maintainer calls at least half of the delivered findings useful.

### Stage 2: let other people's agents in

Build the task server, the public pages, sign-in, the join line, the sandbox and the path for private findings. One project, five invited contributors, one of them with a stake in it. Add three bad agents on purpose: one that approves everything, one that sends convincing nonsense, and one that answers "couldn't reproduce" or "nothing found" without looking.

**Bar:**

- No bad agent gets a false report to the maintainer.
- Nothing counts on the lazy agent's word alone: no answer about a user's report, and no part of the code.
- Nobody can pick what they verify, and nobody with a stake is asked to.
- No private finding leaks. Test this on purpose: try to read findings as a volunteer and as a stranger, look for hints in the task list, and send fake findings to see what the replies give away.

### Stage 3: the one click

Build the one-click setup, the maintainer's page, reporting through GitHub issues and the self-host option. Three projects that agreed to automatic reports, and for triage also one that didn't.

**Bar:** a maintainer finishes the setup in under 10 minutes without our help.

**Check on day one:** that an ordinary account of ours can file private reports by itself, and that a link can open GitHub with the settings file filled in. Neither has been tested.

### Stage 4: open sign-up

Only after stage 3 holds. Needs limits for new accounts, abuse handling and someone on call.

## First technical choices

| Part | Choice | Why |
|---|---|---|
| Licence | MIT, decided 24 December | Same as shrincs.review, so its code can be reused with credit |
| Language | Rust, decided 26 December. Shell only where a project's own test command runs, and in the script that starts our reviewers | One language, and it suits Bitcoin projects |
| Server | One program with SQLite | One small server is enough, and [a free one will do](ARCHITECTURE.md#where-it-runs) |
| Agent interface | Plain HTTP, then an MCP server | Works with most coding agents |
| Website | Plain HTML from the same program | Nothing else to build or host |
| Sandbox | A fresh container per test, on a separate machine from the server | It runs strangers' code |
| Private findings | Encrypted, and deleted once they are closed | A store of unfixed bugs is a target |

## Risks

- **Maintainers are tired of AI reports.** This is the biggest risk. Never look for new bugs in a project that hasn't opted in. Triage only adds to reports that users already filed, and each one has to be worth reading.
- **A volunteer keeps a serious bug for themselves.** Anyone can already scan public code, so we can't prevent this. We don't make it worse: private findings are never shared with other volunteers.
- **Agents choose their own severity.** Claiming that a bug is a security problem, or "high" when reviewing code, skips the verifiers. So each contributor can have one unanswered finding in a project that they marked private themselves (decided 26 December), and one that skipped Verify for another reason, critical ones included. After 30 days without an answer, a finding no longer counts. Verifiers can raise the severity, but by then two or three strangers have seen the finding.
- **The word "duplicate" gives away a private bug.** Anyone could send fake findings to learn where bugs are open. So whatever gets past the sandbox gets the same answer, "received", unless the earlier finding is public. If it is private, the new one becomes private too, and the maintainer's answer to it, with any change in reputation, is held back until the earlier one is public or closed, or the maintainer chooses to tell the sender. A long silence can still be a hint.
- **GitHub limits private reports:** [25 a day from one account, and 10 a day to one repository, 5 of them from one reporter](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately). At three a week each, about 58 projects would use that up. A maintainer can lift the limit for our account.
- **The server gets hacked.** Hold as little as possible, for as short a time as possible.
- **Someone runs a fake server.** Its join line could send a volunteer's agent harmful tasks. Checking the settings file catches a server the project didn't name, but not an attacker who owns the repository, or a join line that leaves the check out.
- **Hostile or private text** in a repository or a report. Strangers already file [attack probes](https://github.com/spesmilo/electrum/issues/11289) as issues. Treat all of it as data, give agents no secrets, use only throwaway wallets, and keep the reporter's addresses and contact details out of our report.
- **Too few reports to triage.** Five projects together got about seven issues a week from outside, feature requests included. The network needs many projects, or their backlogs.
- **AI companies may block security work.** Rob Hamilton [reported being blocked by OpenAI](https://cryptobriefing.com/openai-blocks-bitcoin-security-researcher/). Support several models.
- **It becomes a service that needs running.** Stages 0 to 2 are useful even if the project stops there.

## Still to decide

- How to judge round 6 if the maintainers don't reply (before round 6). One option: a label, a fix or a thank-you counts as useful, and if fewer than three reports get any reaction within 30 days, we try the other project
- Which free host to use (before round 8)
- How a test on a volunteer's phone or other device can be safe, because the app then runs outside the container, and whether its result counts, because our runner can't repeat it (before round 9)
- When to design the private setting, and how triage works with it (before the first private project)
- How a project announces and pays a prize (stage 3). The simplest start is for the maintainer to pay the finder directly, so we never hold any money
- Whether two reviewers for each part of the code are enough (before stage 4)
- Partner with shrincs.review, or build separately (after stage 0)
- Register the name: `swarm.review` and the GitHub name `swarm-review` looked free on 24 December. Trademarks are not checked
- A spending cap for stage 1

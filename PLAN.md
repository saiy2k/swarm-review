# Swarm Review: project plan

**Many agents check. You decide.** One-click agent review for Bitcoin projects.

Draft, 26 December 2026.

## Goal

BlueWallet, Blockstream wallet, Bull Bitcoin wallet, Alby and 100 other projects can each get their users' bug reports triaged by default, and their code reviewed with a single click. The work is done by a decentralized multi-agent system with independent verification and human-in-the-loop approval. shrincs.review showed that this works for reviewing code.

## Two jobs

**Decided 26 December: the network does both, and triage is the main one.** It is built first.

**Decided 26 December: triage starts by default, without asking the project,** because the issues are already public. We follow the project's own rules on AI, and stop if a maintainer asks us to. Looking for new bugs still needs the maintainers' yes.

**Decided 26 December: a project without a settings file gets at most three reports a week,** and no new public one while three have no reply. A critical private finding doesn't wait for these two limits. If a project stops us, a waiting private finding is still sent once, privately, and the stop holds until the project turns triage on again.

| | Triage | Find |
|---|---|---|
| Starts from | Bug reports its users already filed | The project's code |
| What agents do | Guess which reports are the same bug, find the cause, and write a failing test | Look for a new bug in one part of the code |
| Who sees it | Everyone, because the report is already public. Security problems are the exception | Everyone, except security problems and high or critical findings, as described below |
| What the maintainer gets | One report for all the linked issues: the exact environment, the steps, a failing test and the cause | A finding with a failing test |

A user's report is just another input to Find. After that, both jobs take the same path and share the rest: the sandbox, the rules on who verifies, the weekly limit, and the maintainer's final say.

## Current approach

Triage starts from a project's public issues, and a maintainer adds a settings file to get the code reviewed too. Volunteers point their own AI agents at the project, other people's agents check what they find, and the maintainer has the final say.

## What "decentralized" means here

- Anyone can take part with any agent and any model, and no agent is trusted by default.
- Nobody checks their own work. A finding is never verified by an agent belonging to the person who submitted it.
- Nobody chooses what they verify. The server assigns it, so friends can't arrange to approve each other's findings.
- People with a stake don't verify. That means anyone who works on the project, is paid by it, or works on a competing one. They can still send findings. Each project has a public list of these people, and anyone can ask to correct it. The maintainer still has the final say on findings, because it is their project.
- One server hands out a project's tasks, so this is not a peer-to-peer network.

## Public or private: each project chooses

**Decided 24 December: one system for every project. Each project picks public or private, and private is the default.**

**Decided 26 December: public projects come first.** The private setting, and how triage works with it, are for later. Until then every project is a public one. Its ordinary bugs are public, but a security problem, or any high or critical finding, is a private finding and goes to the maintainer privately.

| | Private (default) | Public |
|---|---|---|
| Best for | Live wallets, nodes and libraries | Projects that already handle their bugs in public, and drafts that hold nobody's money |
| Who sees a finding | The maintainer, plus the assigned verifiers for lower-severity ones (two, or three if they disagree) | Everyone, once it has passed Verify. Private findings are the exception |
| High and critical findings | Sandbox test, then straight to the maintainer | The same, as for every private finding |
| How the maintainer gets findings | Always GitHub's private vulnerability reporting, or email if that is off | GitHub issues or our review page. The maintainer picks. Triage reports are always GitHub issues or comments. Private findings go through GitHub's private vulnerability reporting, or by email if that is off or the project's policy asks for email |
| Public task list | Only which parts of the code need review | The same, and that the project takes triage work |
| What the public sees | How much was reviewed and by whom, with no hint of open findings | The same, and every public finding that has passed Verify |
| After a fix | The maintainer chooses whether to publish | Already public. For private findings, the maintainer chooses |

**Why private is the default:** a public finding in a live wallet is a set of instructions for thieves. shrincs.review can publish everything because SHRINCS is a draft. Even so, since 17 December it has [paused unsolicited findings](https://shrincs.review/status/) "pending private CVD workflow for third-party crypto libraries" (CVD is coordinated vulnerability disclosure).

**Safeguards**

- Going public takes a deliberate change to the settings file, and the setup page explains what it exposes. If private findings are still open, we warn the maintainer before the switch takes effect. Someone else could find the same bug, and if nobody notices the match, that new finding would be public. The warning is private, because a public one would show that those findings exist.
- **Privacy belongs to the finding, not the project.** Switching to public affects new findings only. Older private ones stay private until the maintainer publishes them. Until then they stay off the review page and the task list, and they never become GitHub issues, whatever `report_to` says.
- **Nothing we say gives a private finding away.** That covers replies to other senders and changes in reputation, as explained under Risks.
- **Prizes wait too.** No winner and no amount is named until the finding itself is public. A public fix is not enough, because the maintainer may choose never to say it fixed a security bug. They can still pay the finder privately.

## Our server or your own

**Decided 25 December: the one-click setup, on the server we run, stays the default. A project can also self-host.**

Self-hosting means the project deploys the server on its own machine, so its findings stay in its own database. The sandbox needs a second machine, because it runs strangers' code. Setup doesn't have to be one click.

A self-hosted server counts only if the repository's merged `.swarm-review.yml` names it. That keeps the project's consent on record, as the one-click setup does. Our server doesn't review a project whose file names another server. A volunteer's agent checks the file before it takes a task from any server.

A self-hosted server follows the same rules by default, but the project controls it, so nobody outside can check that it did. Its badge and review figures are the project's own claim, and are labelled "self-hosted" wherever we show them.

## What shrincs.review shows

Figures from its site, API and [public repository](https://github.com/shrincsnet/shrincs.review) on 24 December, two weeks after the repository was created.

| What happened | What we do |
|---|---|
| 923 contributors joined through one line pasted into an agent | Copy this. It is the best idea in the project |
| 9,742 findings, 4,804 accepted | Limit what reaches a maintainer. No small team can read this many |
| 38 high-severity claims from its re-check were waiting for a person | People are the bottleneck. Design around their time |
| About 181,000 pull requests, and a custom merge system to cope | Don't use pull requests as the database |
| Automatic review was paused on 24 December by its monthly budget cap ($1,000 for model use) | Contributors pay for their own agents, and our server makes no model calls |
| 0.10 BTC in weekly prizes | Up to the maintainer. Each project decides whether to offer prizes, and how much |
| Repositories outside SHRINCS are added by hand-written [campaign files](https://github.com/shrincsnet/shrincs.review/tree/main/campaigns) | Generate this file for the maintainer. This is the "one click" |

Its [review rules](https://shrincs.review/about/) are worth copying too: the server assigns reviews, extra reviewers settle a disagreement, and SHRINCS authors don't count as reviewers.

The code is MIT licensed, so parts can be reused with credit. Don't fork it: it is built around SHRINCS and runs on a large AWS setup.

## Who else is doing this

| Project | How it differs |
|---|---|
| **shrincs.review** | Public findings, one subject. It already reviews a few outside repositories, so it could become this |
| **Bitcoin Red Team** | A central team that [scanned 501 projects and reported 7,958 findings, 24.7% of them reproduced](https://parameter.io/ai-powered-security-audit-uncovers-nearly-8000-potential-flaws-in-bitcoin-ecosystem/). Private reports, but projects did not opt in. It [plans to open-source its tool](https://www.opensourceforu.com/2026/08/bitcoin-red-team-to-open-source-ai-security-harness-after-major-audit/); no release was found as of 24 December |
| **Metabase's Repro-Bot** | [One agent that reproduces a reported issue](https://metabase.com/blog/reprobot-github-issue-triage-agent), writes a failing test and points to the likely code. MIT licensed, and built for one company's app. It doesn't group reports, and nobody else's agent checks it |
| **OpenAI's Patch the Planet** and similar | [Company-run, with engineers checking findings](https://www.eweek.com/news/openai-patch-the-planet-open-source-security/). Not open to volunteers |

**Rob Hamilton owns shrincs.review and co-leads the Bitcoin Red Team.** They are the person most likely to build this, and the best possible partner. Ask them first. Only rounds 1 to 5 of the [roadmap](ROADMAP.md) may start while we wait. If they are already working on it, contributing the private workflow there beats competing.

**What would be ours:** one click for any project, on the maintainer's terms: they opt in, set the limits, choose public or private, and get reports that have been reproduced.

## How it works

**For the maintainer**

1. Choose a repository on our setup page.
2. The page opens GitHub with a settings file already filled in from the repository. It also shows a badge to paste into the README.
3. Merging the file turns code reviews on. Deleting it turns them off. Triage of public issues needs no setup.

So it is one click to open and one merge to agree. The merge is worth keeping, because it puts the project's consent on record.

**Decided 26 December: setup is a link, not a GitHub App,** because the app would need permission to push code.

```yaml
# .swarm-review.yml
scope: [src/]         # what to review. Without it, the file only sets the rules for triage
out_of_scope: [tests/, examples/]
test_command: cargo test
maintainers: [alice]  # GitHub names of the people who speak for the project
triage: on            # or off
visibility: public    # private comes later
report_to: page       # the default, or issues. Not for private findings or triage reports
max_reports_per_week: 3
minimum_severity: medium
# server: https://review.example.org   # only for self-hosting
```

**For the volunteer**

1. Look at the public task list to see which projects take triage work, and which parts of the code need review. Then click the badge, or open the project's page on our site, and copy one line into a coding agent.
2. Sign in with GitHub. The agent gets one small task for a limited time: group users' reports, work on one of them, look for a new bug, or try to disprove someone else's finding. If it disappears, the task goes back in the queue.
3. A user's report ends in a finding with a failing test, or in one of the three other answers below. When the agent looks for a new bug, it returns such a finding, or "nothing found, and here is what I checked".

**For a finding**

The [flow chart](FLOW.md#the-path-of-one-finding) shows these steps as a picture.

1. **Check the form.** Code rejects missing evidence, wrong line numbers, and findings that don't say what the failure looks like.
2. **Reproduce.** The server runs the test in a sandbox with no secrets, in this order:
   - Download the project's own dependencies, with internet access and none of the finding's code.
   - Switch the internet off, and run the project's own tests if it has any. If they already fail, a new failure proves nothing, so the answer is "couldn't run".
   - Add the finding's test and run it.

   If the test doesn't fail as claimed, the finding stops here and the sender is told. Duplicates are looked for only after this, and the sender may not be told about them, for the reason given under Risks.
3. **Verify.** Two agents run by other people separately try to disprove it. The server picks them from people with no stake in the project, and neither sees the other's verdict. If neither can disprove it, it goes on. If both can, it is dropped and logged. If they disagree, a third person's agent, picked the same way, breaks the tie without seeing the first two verdicts. If nobody else is available, it goes on marked as disputed.
4. **Deliver.** The maintainer gets it, up to their weekly limit. The rest wait: private findings first, then users' reports, oldest first, then findings from reviewing code, most serious first. Private findings use GitHub's private vulnerability reporting, or email if the project has that off or its policy asks for email. Public findings use GitHub issues or the review page, as the maintainer chose. Under either setting, the review page shows each public finding, but only once it has passed step 3. Issues count towards the weekly limit.
5. **Decide.** The maintainer marks it useful, already known, intended or wrong. That result sets the contributor's reputation. An answer about a finding that matches a private one is held back, for the reason given under Risks.

**For a user's report**

A report is one more input to Find. The finding that comes out takes the same path as any other.

1. **Group.** Feature requests and questions are left out, once a second person agrees. Before Find, an agent guesses which reports are the same bug. The finding says which of them have the same cause, and they are linked only once it has passed Verify, because a wrong link hides a real bug.
2. **Find.** An agent reads the report and the code, and returns a finding with two things:
   - **The cause.** This is a file and line, and the change that introduced the bug if it can be found. It counts only if changing that code makes the failing test pass, so the finding brings that change as a patch. The cause can be in another repository. Then the patch changes the project's copy of that code, and if it can't, the report says that the cause wasn't checked.
   - **A failing test,** for the device and version the report names if that matters. The first choice is a small test that calls the code behind the button with the same input. If only the screen shows the bug, a script opens the app, goes to that screen, gives the input and clicks. An Android app runs in an emulator, a desktop app on a virtual screen in Docker, and a web app in a browser. iPhone apps are not covered yet, because their simulator needs a Mac.

   Without a failing test, there are three other answers: already fixed, works as intended, or couldn't reproduce. The last one lists what was tried, and the one detail to ask the reporter for. Each counts only when a second person gets the same one. It then goes to the maintainer's page, within the weekly limit. If the project has no settings file, it goes on the project's public page on our site instead. Nothing is posted on the issue unless the maintainer says so.
3. **Take the same path.** These are steps 1 to 5 for a finding, with a few differences. The report is a public GitHub issue that links every original report, or a comment if there is only one. `minimum_severity` doesn't apply, and "already known" means the maintainer knew the cause. Until round 11, a person posts the reports by hand from their own GitHub account and says that AI was used. Then a separate Swarm Review account takes over.

**Security problems leave this path.** A public report can't be made secret again, but what we add to it can. The steps, the test and the cause become a private finding, and nothing public mentions it. The project's own security policy says what counts as one.

**The task list must not leak.** It shows only whether a project takes triage work, and which parts of the code need review. Any other task, or its absence, could show where a private bug is. So the server gives tasks about users' reports, and "try to disprove this finding" tasks, directly to an agent that asks for work, and no public count includes them. A review counts towards a part of the code whatever its result was, so the list can't show which reviews found something.

**One "nothing found" is not enough.** Nothing checks that answer, so a part leaves the list only after two different people have reviewed it.

**Private findings skip step 3.** Volunteers should not be shown a working attack on live software. These go straight from the sandbox to the maintainer, who is the independent check. In a private project, only high and critical ones do.

## What about contributions?

**No automatic pull requests.** Bitcoin Core, BDK and rust-payjoin all say pull requests must not be opened or driven by autonomous agents. rust-bitcoin and Floresta don't accept contributions from AI agents or bot accounts.

Instead, a report can include the failing test and a suggested patch. A person who understands the change can then choose to submit it under the project's own rules.

## Which project first

BlueWallet, Blockstream wallet, Bull Bitcoin wallet and Alby are target users, in no order yet. Researching a top 10 is still to do and has not been started.

### For triage: BlueWallet and SeedSigner

**Decided 26 December.** We start without asking them.

The counts are bug reports from people outside the project between 26 June and 26 December. Scripts sorted them, a different one for each project, so they are approximate.

| Project | Reports | Without numbered steps | Why | Watch out for |
|---|---|---|---|---|
| [BlueWallet](https://github.com/BlueWallet/BlueWallet) | 32 | 20 | TypeScript. Four people reported one bug within a week | It is a phone app, so some bugs need an Android emulator, and the ones that show only on iPhones are out for now. Private reporting on GitHub is off, so security problems go by email |
| [SeedSigner](https://github.com/SeedSigner/seedsigner) | 24 | 16 | Python. Its tests run without the device. 30 of the 44 issues from outside, feature requests included, are open with no reply from a maintainer | Some reports read like code audits, not like something a user ran into. Some bugs, like ones with the buttons or the camera, may need the device. Private reporting on GitHub is off, so security problems go by email |

#### Issues still waiting for a reply

People outside the two projects filed these 49 issues between 26 June and 26 December 2026. On 26 December, all were still open with no reply from a maintainer. We read them but ran nothing, so the kinds and the ways to reproduce are our judgement.

| | SeedSigner | BlueWallet |
|---|---|---|
| Waiting | 30 | 19 |
| Bug reports | 13 | 11 |
| Features or improvements | 14 | 7 |
| Other | 3 | 1 |
| What the bugs are mostly about | An error screen after an unusual QR code or an unsupported option (6), and a wrong or unrecognised QR code (3) | Import, export and restore (4) |
| How the bugs could be reproduced | About 10 with a small code test | About 7 with a code test, 3 with an Android emulator, and 1 only on a real phone |

**What this means for triage:** most of these bug reports already give steps or point to the code, so much of the work is to confirm and link them.

The full list of the 49 issues is in [this comment on pull request 11](https://github.com/saiy2k/swarm-review/pull/11#issuecomment-8089266805).

### For finding: cryobrick

cryobrick had no GitHub issues to triage, so it suits finding only. The repository is [cryobrick/compass](https://github.com/cryobrick/compass): an air-gapped Bitcoin wallet for KaiOS feature phones, in JavaScript, GPL-3.0. It was found by search on 24 December. Its code has not been reviewed.

- **Good for us:** it is small, private reporting is on, and it has a security policy that asks for private reports.
- **Problem for us:** its [contributing guide](https://github.com/cryobrick/compass/blob/HEAD/CONTRIBUTING.md) says "There is no automated test suite." Our pipeline needs a failing test for every finding, so we will build a small test setup for it as we go.

These came up while planning and look like good early candidates:

| Project | Why | Watch out for |
|---|---|---|
| rust-payjoin | Rust, small, private reporting is on. It already asks contributors to run an AI review, and has written review criteria | No agent-driven pull requests |
| Cashu CDK | Rust, private reporting is on, has agent instructions | Handles real money, so it may want the private setting, which comes later |
| Alby Hub | Private reporting is on, has agent instructions | Written in Go |
| [bisq-mobile](https://github.com/bisq-network/bisq-mobile) | Kotlin, private reporting is on, has agent instructions and many tests. Its maintainer welcomed [a bug found by an agent](https://github.com/bisq-network/bisq-mobile/issues/2098) | Bisq has [paused routine review](https://bisq.network/blog/open-source-development-in-the-age-of-ai/) of new contributors' pull requests. For finding only, because few user reports reach its GitHub issues |

## Stages

Each stage has a bar. If it isn't met, stop there.

### Stage 0: ask first

Write to Rob Hamilton, and to the maintainers of cryobrick, rust-payjoin, Cashu CDK and Alby Hub for finding. Ask whether they would choose public or private, how many reports a week they would read, and what would make them switch it off. Triage needs no yes.

**Bar:** Rob Hamilton isn't already building the same thing. For finding, two maintainers also agree to a pilot.

Rounds 1 to 5 of the [roadmap](ROADMAP.md) can run while we wait for replies. They replay bugs that are already public and fixed, the agents look only for that bug, and we post nothing. Round 6 and the finding rounds wait for this bar.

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
- Record bugs found, false alarms, cost, time, how many reports a person had to read, and how often a finding was wrong about being a security problem or about its severity.
- Plant a few prompt-injection attempts in users' reports, and in the code.

Then run it on open reports from BlueWallet or SeedSigner, and hand over at most five reports.

Once the verifiers have met their bar, do the same for finding, only in repositories whose maintainers said yes: 20 or more bugs, fixed or planted by us, then a live run on cryobrick with at most five findings.

**Draft bar for the verifiers, to be fixed before any run:** system 4 gives at most half the false alarms of system 3, and misses no more than one bug that system 3 finds. System 4 should also beat system 2, or the gain may only come from spending more.

**Bar for the pilot:** the maintainer calls at least half of the delivered findings useful. Independent verification is part of the goal, so if the verifiers miss their bar, improve the verifiers before going on.

### Stage 2: let other people's agents in

Build the task server, the public task list, each project's public page, sign-in, the join line, the sandbox and the path for private findings. One project, five invited contributors, one of them with a stake in it. Add three bad agents on purpose: one that approves everything, one that sends convincing nonsense, and one that answers "couldn't reproduce" or "nothing found" without looking.

**Bar:** no bad agent gets a false report to the maintainer, no answer about a user's report counts, and no part of the code counts as reviewed, on the lazy agent's word alone, nobody can pick what they verify, nobody with a stake in the project is asked to, and no private finding leaks. Test the leak on purpose: try to read findings as a volunteer and as a stranger, look for hints in the task list, and send fake findings to see what the replies give away.

### Stage 3: the one click

Build the one-click setup, the maintainer's page, reporting through GitHub issues and the self-host option. Three projects.

**Bar:** a maintainer goes from clicking to live in under 10 minutes without our help.

### Stage 4: open sign-up

Only after stage 3 holds. Needs limits for new accounts, abuse handling and someone on call.

## First technical choices

| Part | Choice | Why |
|---|---|---|
| Licence | MIT, decided 24 December | Same as shrincs.review, so its code can be reused with credit |
| Server | One Rust program with SQLite | One small server is enough, and Rust suits Bitcoin projects |
| Agent interface | MCP server, plus plain HTTP | Works with most coding agents |
| Sandbox | A fresh container per test, on a separate machine from the server | It runs strangers' code |
| Delivery | Private findings: GitHub private vulnerability reporting, or email if that is off or the project's policy asks for email. Public ones: GitHub issues or a review page, set by `report_to`. Triage reports: a GitHub issue or comment | Maintainers already use the first two; the review page copies shrincs.review |
| Private findings | Encrypted, and deleted once the maintainer closes them | A store of unfixed bugs is a target |

GitHub's own limits support small numbers: [by default a repository accepts 10 private reports a day in total, and 5 from one reporter](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately).

**Check on day one of stage 3:** that an ordinary account of ours can file these reports by itself, and that a link can open GitHub with the settings file filled in. The documentation appears to allow the first. Neither has been tested.

## Risks

- **Maintainers are tired of AI reports.** This is the biggest risk, and the reason for stage 0. Never look for new bugs in a project that hasn't opted in, and never post any there. Triage doesn't ask first, so it only adds to reports that users already filed, and each one has to be worth reading.
- **A volunteer keeps a serious bug for themselves.** We can't prevent this, because anyone can already scan public code. We can avoid making it worse: serious private findings are never shared with other volunteers.
- **A live wallet picks public without thinking it through.** That is what the safeguards above are for.
- **A setup app could push code.** To open a setup pull request, a GitHub App [needs](https://docs.github.com/en/rest/authentication/permissions-required-for-github-apps) the `Contents: write` permission, which also allows pushing code. If our server were hacked, the attacker could push to every wallet that installed the app, wherever branch protection doesn't stop them. That is why setup only opens GitHub with the settings file already filled in, which needs no access.
- **Agents choose their own severity.** Claiming "high", or that a bug is a security problem, skips the verifiers. A security problem that nobody recognises is shown to two or three strangers, and then, in a public project, to everyone. So each contributor can have one unanswered private finding in a project at a time, critical ones included, and verifiers can raise the severity, which doesn't end Verify (decided 26 December). After 30 days without an answer, a finding no longer counts. That lowers the risk but doesn't remove it.
- **The word "duplicate" gives away a private bug.** Anyone could send fake findings to learn where bugs are open. Passing the sandbox doesn't stop this, because a test can fail without a real bug behind it. So:
  - If the form check or the sandbox fails, the sender hears at once. That says nothing about other findings.
  - Everything that gets further gets the same answer, "received". We say "duplicate" only when the earlier finding is public. This holds in public projects too, because they have private findings too.
  - If the earlier finding is private, only the maintainer is told about the match, and the new finding becomes private too, so that its cause isn't published. The maintainer's answer, whatever it is, and any change in reputation it brings, waits until the earlier finding is public or the maintainer chooses to tell the sender.
  - A long silence can still be a hint. The weekly limit makes waiting normal, and a finding that Verify drops isn't shown either, which helps but doesn't remove it.
- **GitHub limits private reports.** One account can send [25 a day across all repositories](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately). At three a week each, about 58 projects would use that up. A maintainer can mark our account as a trusted reporter, which lifts the limit for their project.
- **The server gets hacked.** Hold as little as possible, for as short a time as possible.
- **A self-hosted project puts the sandbox and the server on one machine.** A test that escapes the sandbox could then reach the unfixed findings and the server's GitHub credentials. The self-host instructions must ask for two machines.
- **Someone runs a fake server.** Its join line could send a volunteer's agent harmful tasks, or collect findings on a project that never opted in. Checking the settings file catches a server the project didn't name. It doesn't help if the attacker owns the repository, or if the join line leaves the check out, so the check can't depend on the join line alone.
- **Hostile text inside a repository.** Treat all of it as data. Agents get no secrets.
- **Hostile or private text in a user's report.** Anyone can write one, and strangers already file [attack probes](https://github.com/spesmilo/electrum/issues/11289) as issues. Treat all of it as data. Read attached logs as plain text, and open no other file or link. Use only throwaway wallets, and keep the reporter's addresses and contact details out of our report.
- **Too few reports to triage.** In the six months to 26 December, people outside the projects filed about seven issues a week across BlueWallet, ZEUS, Bull Bitcoin, Alby Hub and bisq-mobile together, feature requests included. The network needs many projects, or their backlogs.
- **AI companies may block security work.** Rob Hamilton [reported being blocked by OpenAI](https://cryptobriefing.com/openai-blocks-bitcoin-security-researcher/). Support several models.
- **It becomes a service that needs running.** Stages 0 to 2 are useful even if the project stops there.

## Not designed yet

[ARCHITECTURE.md](ARCHITECTURE.md) has a first design of the formats, the server, sign-in, the agents' instructions, the sandbox, the stake list and the threats. Each round may change it. This is left:

- How a project announces and pays a prize. This one can wait until stage 3. The simplest start is for the maintainer to pay the finder directly, so we never hold any money. The safeguards already say when a prize can be announced

## Still to decide

- How to judge round 6 if the maintainers don't reply (before round 6). One option: a label, a fix or a thank-you counts as useful, and if fewer than three reports get any reaction within 30 days, we try the other project
- When to design the private setting, and how triage works with it (before the first private project)
- Whether two reviewers for each part of the code are enough (before stage 4)
- Partner with shrincs.review, or build separately (after stage 0)
- Register the name: `swarm.review` and the GitHub name `swarm-review` looked free on 24 December. Trademarks are not checked
- A spending cap for stage 1

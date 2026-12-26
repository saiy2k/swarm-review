# Swarm Review: project plan

**Many agents check. You decide.** One-click agent review for Bitcoin projects.

Draft, 26 December 2026.

## Goal

BlueWallet, Blockstream wallet, Bull Bitcoin wallet, Alby and 100 other projects can each replicate what shrincs.review did, with a single click: a decentralized multi-agent system with independent verification and human-in-the-loop approval.

## Two jobs

**Decided 26 December: the network does both.**

| | Find | Triage |
|---|---|---|
| Starts from | The project's code | Bug reports its users already filed |
| What agents do | Look for a new bug in one part of the code | Guess which reports are the same bug, find the cause, and write a failing test |
| Who sees it | Private by default, as described below | Every volunteer, because the report is already public. Security problems are the exception |
| What the maintainer gets | A finding with a failing test | One report for all the linked issues: the exact environment, the steps, a failing test and the cause |

A user's report is just another input to Find. After that, both jobs take the same path and share the rest: the sandbox, the rules on who verifies, the weekly limit, and the maintainer's final say.

## Current approach

A maintainer installs a GitHub App, volunteers point their own AI agents at the project, other people's agents check what they find, and the maintainer has the final say.

## What "decentralized" means here

- Anyone can take part with any agent and any model, and no agent is trusted by default.
- Nobody checks their own work. A finding is never verified by an agent belonging to the person who submitted it.
- Nobody chooses what they verify. The server assigns it, so friends can't arrange to approve each other's findings.
- People with a stake don't verify. That means anyone who works on the project, is paid by it, or works on a competing one. They can still send findings. Each project has a public list of these people, and anyone can ask to correct it. The maintainer still has the final say on findings, because it is their project.
- One server hands out a project's tasks, so this is not a peer-to-peer network.

## Public or private: each project chooses

**Decided 24 December: one system for every project. Each project picks public or private, and private is the default.**

| | Private (default) | Public |
|---|---|---|
| Best for | Live wallets, nodes and libraries | Drafts and specifications that hold nobody's money |
| Who sees a finding | The maintainer, plus the assigned verifiers for lower-severity ones (two, or three if they disagree) | Everyone, once its test has failed in the sandbox |
| High and critical findings | Sandbox test, then straight to the maintainer | Verified by agents like the rest, then a person must confirm |
| How the maintainer gets findings | Always GitHub's private vulnerability reporting | GitHub issues or our review page. The maintainer picks |
| Public task list | Which parts of the code need review, and triage tasks | Every open task, except ones about private findings |
| What the public sees | How much was reviewed and by whom, and triage reports, with no hint of open findings | Everything, except private findings |
| After a fix | The maintainer chooses whether to publish | Already public |

**Why private is the default:** a public finding in a live wallet is a set of instructions for thieves. shrincs.review can publish everything because SHRINCS is a draft. Even so, since 17 December it has [paused unsolicited findings](https://shrincs.review/status/) "pending private CVD workflow for third-party crypto libraries" (CVD is coordinated vulnerability disclosure).

**Safeguards**

- Going public takes a deliberate change to the settings file, and the app explains what it exposes. If private findings are still open, the app warns the maintainer before the switch takes effect. Someone else could find the same bug, and that new finding would be public. The warning is private, because a public one would show that those findings exist.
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

**Rob Hamilton owns shrincs.review and co-leads the Bitcoin Red Team.** They are the person most likely to build this, and the best possible partner. Ask them first. Only rounds 1 and 2 of the [roadmap](ROADMAP.md), and triage replays, may start while we wait. If they are already working on it, contributing the private workflow there beats competing.

**What would be ours:** one click for any project, on the maintainer's terms: they opt in, set the limits, choose public or private, and get findings that have been reproduced.

## How it works

**For the maintainer**

1. Click **Install** and choose one repository.
2. The app opens one pull request with a settings file and a README badge, filled in from the repository.
3. Merging it turns reviews on. Deleting the file turns them off.

So it is one click to install and one merge to agree. The merge is worth keeping, because it puts the project's consent on record.

```yaml
# .swarm-review.yml
scope: [src/]
out_of_scope: [tests/, examples/]
test_command: cargo test
visibility: private   # or public
report_to: page       # the default, or issues. Used only by public projects
max_reports_per_week: 3
minimum_severity: medium
# server: https://review.example.org   # only for self-hosting
```

**For the volunteer**

1. Look at the public task list to see what needs doing, then click the badge and copy one line into a coding agent.
2. Sign in with GitHub. The agent gets one small task for a limited time: look for a bug, work on a user's report, or try to disprove someone else's finding. If it disappears, the task goes back in the queue.
3. When it looks for a bug, it returns either "nothing found, and here is what I checked" or a finding with a failing test. A user's report ends in a finding too, or in one of the three other answers below.

**For a finding**

The [flow chart](FLOW.md#the-path-of-one-finding) shows these steps as a picture.

1. **Check the form.** Code rejects missing evidence, wrong line numbers, and findings that don't say what the failure looks like.
2. **Reproduce.** The server runs the test in a sandbox with no secrets, in this order:
   - Download the project's own dependencies, with internet access and none of the finding's code.
   - Switch the internet off, and run the project's own tests if it has any. If they already fail, a new failure proves nothing, so the answer is "couldn't run".
   - Add the finding's test and run it.

   If the test doesn't fail as claimed, the finding stops here and the sender is told. Duplicates are looked for only after this, and the sender may not be told about them, for the reason given under Risks.
3. **Verify.** Two agents run by other people separately try to disprove it. The server picks them from people with no stake in the project, even when the task is on the public list, and neither sees the other's verdict. If neither can disprove it, it goes on. If both can, it is dropped and logged. If they disagree, a third person's agent, picked the same way, breaks the tie without seeing the first two verdicts. If nobody else is available, it goes on marked as disputed.
4. **Deliver.** The maintainer gets it, up to their weekly limit. The rest wait, most serious first. Private findings use GitHub's private vulnerability reporting. Public findings use GitHub issues or the review page, as the maintainer chose. Under either setting, the review page shows each public finding once it has passed step 2. Only findings that have also been through step 3 become issues, and issues count towards the weekly limit.
5. **Decide.** The maintainer marks it useful, already known, intended or wrong. That result sets the contributor's reputation. An "already known" that points to a private finding is held back, for the reason given under Risks.

**For a user's report**

A report is one more input to Find. The finding that comes out takes the same path as any other.

1. **Group.** Before Find, an agent guesses which reports are the same bug. They are linked only after step 2 shows the same cause, because a wrong link hides a real bug.
2. **Find.** An agent reads the report and the code, and returns a finding with two things:
   - **The cause.** This is a file and line, and the change that introduced the bug if it can be found. It counts only if changing that code makes the failing test pass. The cause can be in another repository.
   - **A failing test,** for the device and version the report names if that matters. The first choice is a small test that calls the code behind the button with the same input. If only the screen shows the bug, a script opens the app, goes to that screen, gives the input and clicks. A phone app runs in a simulator, a desktop app on a virtual screen in Docker, and a web app in a browser.

   Without a failing test, there are three other answers: already fixed, works as intended, or couldn't reproduce. The last one lists what was tried, and the one detail to ask the reporter for. Each counts only when a second person gets the same one. It then goes to the maintainer's page, within the weekly limit. Nothing is posted on the issue unless the maintainer says so.
3. **Take the same path.** These are steps 1 to 5 for a finding, with a few differences. In every project, private ones too, the report is a public GitHub issue that links every original report, or a comment if there is only one. `minimum_severity` doesn't apply, and "already known" means the maintainer knew the cause.

**Security problems leave this path.** A public report can't be made secret again, but what we add to it can. The steps, the test and the cause become a finding, which is private unless the project chose public. In a private project, a report that describes a security problem never becomes a public task. If the work shows one later, nothing public mentions it.

**The task list must not leak.** It never shows a "try to disprove this finding" task for a private finding, because each one means a bug may exist. That includes older findings in a project that has since switched to public. The server gives those directly to an agent that asks for work, and no public count includes them. A review counts towards a part of the code whatever its result was, so the list can't show which reviews found something.

**One "nothing found" is not enough.** Nothing checks that answer, so a part leaves the list only after two different people have reviewed it.

**High and critical private findings skip step 3.** Volunteers should not be shown a working attack on live software. These go straight from the sandbox to the maintainer, who is the independent check.

## What about contributions?

**No automatic pull requests.** Bitcoin Core, BDK and rust-payjoin all say pull requests must not be opened or driven by autonomous agents. rust-bitcoin and Floresta don't accept contributions from AI agents or bot accounts.

Instead, a report can include the failing test and a suggested patch. A person who understands the change can then choose to submit it under the project's own rules.

## Which project first

**cryobrick is first.** The repository is [cryobrick/compass](https://github.com/cryobrick/compass): an air-gapped Bitcoin wallet for KaiOS feature phones, in JavaScript, GPL-3.0. It was found by search on 24 December. Its code has not been reviewed and its maintainers have not been contacted.

- **Good for us:** it is small, private reporting is on, and it has a security policy that asks for private reports.
- **Problem for us:** its [contributing guide](https://github.com/cryobrick/compass/blob/HEAD/CONTRIBUTING.md) says "There is no automated test suite." Our pipeline needs a failing test for every finding, so we will build a small test setup for it as we go.

BlueWallet, Blockstream wallet, Bull Bitcoin wallet and Alby are target users, in no order yet. Researching a top 10 is still to do and has not been started. No project has been contacted.

These came up while planning and look like good early candidates:

| Project | Why | Watch out for |
|---|---|---|
| rust-payjoin | Rust, small, private reporting is on. It already asks contributors to run an AI review, and has written review criteria | No agent-driven pull requests |
| Cashu CDK | Rust, private reporting is on, has agent instructions | Handles real money, so keep it private |
| Alby Hub | Private reporting is on, has agent instructions | Written in Go |
| [bisq-mobile](https://github.com/bisq-network/bisq-mobile) | Kotlin, private reporting is on, has agent instructions and many tests. Its maintainer welcomed [a bug found by an agent](https://github.com/bisq-network/bisq-mobile/issues/2098) | Bisq has [paused routine review](https://bisq.network/blog/open-source-development-in-the-age-of-ai/) of new contributors' pull requests. For finding only, because few user reports reach its GitHub issues |

### Test projects for triage

**Decided 26 December: BlueWallet and SeedSigner.** cryobrick had no GitHub issues to triage. Neither of the two has been contacted.

The counts are bug reports from people outside the project between 26 June and 26 December. Scripts sorted them, a different one for each project, so they are approximate.

| Project | Reports | Without numbered steps | Why | Watch out for |
|---|---|---|---|---|
| [BlueWallet](https://github.com/BlueWallet/BlueWallet) | 32 | 20 | TypeScript. Four people reported one bug within a week | It is a phone app, so some bugs need a simulator. Private reporting on GitHub is off, so security problems go by email |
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

**What this means for triage:** most of these bug reports already give steps or point to the code. Confirming, linking and ranking them should help more than explaining the cause.

<details>
<summary>All 49 issues, with shortened titles</summary>

| Project | Issue | Title | Kind | How to reproduce |
|---|---|---|---|---|
| SeedSigner | [948](https://github.com/SeedSigner/seedsigner/issues/948) | Add CodeQL security checks to CI | Feature | – |
| SeedSigner | [975](https://github.com/SeedSigner/seedsigner/issues/975) | Custom derivation path accepts no characters | Bug | Emulator, or the device |
| SeedSigner | [978](https://github.com/SeedSigner/seedsigner/issues/978) | Setup fails on Python 3.14 | Bug | Clean install |
| SeedSigner | [981](https://github.com/SeedSigner/seedsigner/issues/981) | Dice entry only accepts a joystick click | Feature | – |
| SeedSigner | [982](https://github.com/SeedSigner/seedsigner/issues/982) | Can't export multisig Taproot xpub | Bug | Code test |
| SeedSigner | [989](https://github.com/SeedSigner/seedsigner/issues/989) | Add a safety margin to dice rolls | Feature | – |
| SeedSigner | [997](https://github.com/SeedSigner/seedsigner/issues/997) | SD card or QR | Discussion | – |
| SeedSigner | [1004](https://github.com/SeedSigner/seedsigner/issues/1004) | Final photo is the least-checked randomness | Bug | Code test; camera part needs the device |
| SeedSigner | [1006](https://github.com/SeedSigner/seedsigner/issues/1006) | Xpub QR formats are swapped | Bug | Code test |
| SeedSigner | [1017](https://github.com/SeedSigner/seedsigner/issues/1017) | "Free GLM scan" | Not about the project | – |
| SeedSigner | [1019](https://github.com/SeedSigner/seedsigner/issues/1019) | Warn if no multisig key matches a loaded seed | Feature | – |
| SeedSigner | [1024](https://github.com/SeedSigner/seedsigner/issues/1024) | Pin the remaining build inputs | Feature | – |
| SeedSigner | [1028](https://github.com/SeedSigner/seedsigner/issues/1028) | Fix 4 practical limitations | Feature | – |
| SeedSigner | [1029](https://github.com/SeedSigner/seedsigner/issues/1029) | Check QR structure before reading it | Feature | – |
| SeedSigner | [1031](https://github.com/SeedSigner/seedsigner/issues/1031) | Add or edit a passphrase from the seed menu | Feature | – |
| SeedSigner | [1035](https://github.com/SeedSigner/seedsigner/issues/1035) | Stronger error correction for SeedQRs | Feature | – |
| SeedSigner | [1037](https://github.com/SeedSigner/seedsigner/issues/1037) | Choose the account number | Feature | – |
| SeedSigner | [1045](https://github.com/SeedSigner/seedsigner/issues/1045) | Error when a cosigner has no key origin | Bug | Code test |
| SeedSigner | [1049](https://github.com/SeedSigner/seedsigner/issues/1049) | Rotate the display by 180° | Feature | – |
| SeedSigner | [1058](https://github.com/SeedSigner/seedsigner/issues/1058) | Error on a malformed signmessage QR | Bug | Code test |
| SeedSigner | [1062](https://github.com/SeedSigner/seedsigner/issues/1062) | More signmessage edge cases | Bug | Code test |
| SeedSigner | [1074](https://github.com/SeedSigner/seedsigner/issues/1074) | Address Explorer fails on a custom path | Bug | Code test |
| SeedSigner | [1081](https://github.com/SeedSigner/seedsigner/issues/1081) | crypto-account multisig QR not recognised | Bug | Code test |
| SeedSigner | [1084](https://github.com/SeedSigner/seedsigner/issues/1084) | 24-word SeedQR uses the wrong grid size | Bug | Code test |
| SeedSigner | [1091](https://github.com/SeedSigner/seedsigner/issues/1091) | Settings QR errors on malformed data | Bug | Code test |
| SeedSigner | [1100](https://github.com/SeedSigner/seedsigner/issues/1100) | Speed up fingerprint matching | Improvement | – |
| SeedSigner | [1117](https://github.com/SeedSigner/seedsigner/issues/1117) | Keep public keys on the device until spending | Feature | – |
| SeedSigner | [1119](https://github.com/SeedSigner/seedsigner/issues/1119) | Taproot message signature doesn't verify | Bug | Code test |
| SeedSigner | [1121](https://github.com/SeedSigner/seedsigner/issues/1121) | BTC Migration Kit compatibility report | Request for testing | – |
| SeedSigner | [1125](https://github.com/SeedSigner/seedsigner/issues/1125) | Custom paths in address tools | Feature | – |
| BlueWallet | [8854](https://github.com/BlueWallet/BlueWallet/issues/8854) | Android backup works despite `allowBackup=false` | Bug | Emulator; may need a real phone |
| BlueWallet | [8857](https://github.com/BlueWallet/BlueWallet/issues/8857) | Last languages hidden behind the navigation bar | Bug | Emulator |
| BlueWallet | [8860](https://github.com/BlueWallet/BlueWallet/issues/8860) | Multisig Share button cut off | Bug | Emulator |
| BlueWallet | [8879](https://github.com/BlueWallet/BlueWallet/issues/8879) | Send silently switches to another wallet | Bug | Code test |
| BlueWallet | [8881](https://github.com/BlueWallet/BlueWallet/issues/8881) | xpub at a short or testnet path imports as legacy | Bug | Code test |
| BlueWallet | [8882](https://github.com/BlueWallet/BlueWallet/issues/8882) | Same key imported twice doubles the balance | Bug (may be by design) | Code test |
| BlueWallet | [8884](https://github.com/BlueWallet/BlueWallet/issues/8884) | Watch-only backup drops path and fingerprint | Bug | Code test |
| BlueWallet | [8895](https://github.com/BlueWallet/BlueWallet/issues/8895) | Copy transaction amounts | Feature | – |
| BlueWallet | [8958](https://github.com/BlueWallet/BlueWallet/issues/8958) | Several address types in one wallet | Feature | – |
| BlueWallet | [8974](https://github.com/BlueWallet/BlueWallet/issues/8974) | SOCKS5 proxy setting | Feature | – |
| BlueWallet | [8975](https://github.com/BlueWallet/BlueWallet/issues/8975) | BIP-353 names for Silent Payments | Feature | – |
| BlueWallet | [9127](https://github.com/BlueWallet/BlueWallet/issues/9127) | iPhone Duo support | Feature | – |
| BlueWallet | [9145](https://github.com/BlueWallet/BlueWallet/issues/9145) | Web version offered as a branch | Offer | – |
| BlueWallet | [9149](https://github.com/BlueWallet/BlueWallet/issues/9149) | Transaction and its fee bump both shown | Bug | Code test with a fake server |
| BlueWallet | [9160](https://github.com/BlueWallet/BlueWallet/issues/9160) | Make the Android build reproducible | Feature | – |
| BlueWallet | [9167](https://github.com/BlueWallet/BlueWallet/issues/9167) | Spanish passphrase label is wrong again | Bug | Code test |
| BlueWallet | [9221](https://github.com/BlueWallet/BlueWallet/issues/9221) | Play Protect's "Learn more" opens BlueWallet | Bug | Real phone |
| BlueWallet | [9233](https://github.com/BlueWallet/BlueWallet/issues/9233) | Import and restore give wrong addresses in six cases | Bug | Code test |
| BlueWallet | [9259](https://github.com/BlueWallet/BlueWallet/issues/9259) | Show PayNyms instead of payment codes | Feature | – |

</details>

## Projects by Indian Bitcoiners

Checked on 24 December, starting from the [Bitshala fellowship page](https://bitshala.org/fellowship/), its [November newsletter](https://bitshala.org/blogs/newsletter-nov-2026/) and the [BOSS Summit agenda](https://bitshala.org/boss/), then GitHub and web searches. This is everything found, not a complete list. None of these projects has been contacted.

Most fellows work on projects that were started elsewhere, so there are two lists. Being a fellow doesn't prove someone is Indian, because the programme is also open to other countries. The "Link to India" column says what each entry rests on.

### Built in India, or closely linked to it

| Project | What it is | Link to India | Private reporting on GitHub |
|---|---|---|---|
| [cryobrick Compass](https://github.com/cryobrick/compass) | Wallet for feature phones, JavaScript | Its founder is a Bitshala fellow and [calls it an Indian startup](https://x.com/bitshala_org/status/2086702111765774532) | On |
| [Shroud](https://github.com/CypherCommons/shroud) | Silent Payments mobile wallet, forked from BlueWallet, TypeScript. Work in progress. Sister projects: [shroud-indexer](https://github.com/CypherCommons/shroud-indexer) and [silent-pay](https://github.com/Bitshala-Incubator/silent-pay) | Both fellows working on it list India on GitHub | On |
| [ngx_l402](https://github.com/ngx-l402/ngx-l402) | Lightning payments for web APIs, an Nginx module in Rust. Related: [l402_middleware](https://github.com/DhananjayPurohit/l402_middleware) | Two of its three main contributors are fellows. The lead's location is not confirmed | On |
| [Bitcoin Keeper](https://github.com/KeeperCommunity/bitcoin-keeper) | Multisig mobile wallet, TypeScript. Also [Keeper Desktop](https://github.com/KeeperCommunity/keeper-desktop), in Rust | Started by BitHyve, whose founder is [described as based in India](https://afrobitcoin.org/?p=6016). The company is also listed as UK-based | On (off for Desktop) |
| [OpenSwap](https://github.com/citadel-foss/openswap) (was Coinswap) | Private swaps between users, Rust. Beta, with experimental mainnet use | Bitshala's founder is a main contributor. It extends Chris Belcher's earlier work | Off. Reports go by email |
| [Bitcoin Tribe](https://github.com/bithyve/bitcoin-tribe) | Wallet for bitcoin and RGB assets, TypeScript | BitHyve, as above | Off |
| [Cypherock X1](https://github.com/Cypherock/x1_wallet_firmware) | Hardware wallet firmware, C. Supports many coins, not only bitcoin | [Announced from New Delhi as made in India](https://www.business-standard.com/content/specials/made-in-india-blockchain-cold-wallet-becomes-the-highest-rated-hardware-wallet-in-the-world-124010400749_1.html), in a company press release | Off. Has its own [bug bounty](https://www.cypherock.com/bug-bounty) |
| [Formstr](https://github.com/formstr-hq) | Forms, calendar, files and email on Nostr, TypeScript | Two fellows work on it. The lead's location is not confirmed | Off |
| [SeedSigner ESP32 bootloader](https://github.com/wolgwang1729/seedsigner-esp32-bootloader) | Secure boot for low-cost signing devices, C | A fellow's own project; lists New Delhi on GitHub | Off |
| [Lightning Soundbox](https://github.com/yantra-commons/Lightning-Soundbox) | Speaks payment confirmations for shops, C++ | Its GitHub organisation lists India | Off |
| [Sattle](https://github.com/sattle-tech/sattle) | Bill splitting over Lightning or UPI, TypeScript | Two fellows built it | Off |
| [Nostr Storage Orchestrator](https://github.com/itsmanasdash/nostr-storage-orchestrator) | Shared storage over Nostr, TypeScript | A fellow's own project | Off |
| [PlebQR India](https://github.com/anipy1/plebqr-india) | Pays Indian merchants over Lightning, Dart. Last updated in January | Made for India. The author's location is not confirmed | Off |

**Found, but not worth reviewing:** [rust-coinselect](https://github.com/Bitshala-Incubator/rust-coinselect) is archived, [nostr_console](https://github.com/vishalxl/nostr_console) is retired, and the [Post-Quantum Readiness Handbook](https://github.com/jainanubha/Post-Quantum-Bitcoin-Readiness-Handbook) and [Bitshala Learn](https://github.com/Bitshala-Incubator/bitshala-learn) are teaching material.

### Started elsewhere, with Bitshala fellows contributing

| Area | Projects |
|---|---|
| Wallets and signing devices | [ZEUS](https://github.com/ZeusLN/zeus), [Stable Channels](https://github.com/toneloc/stable-channels), [SeedSigner](https://github.com/SeedSigner/seedsigner), [Krux](https://github.com/selfcustody/krux), [Embit](https://github.com/diybitcoinhardware/embit), [bitcoin-vision](https://github.com/penlock-io/bitcoin-vision) |
| Libraries and ecash | [rust-esplora-client](https://github.com/bitcoindevkit/rust-esplora-client) (BDK), [Fedimint](https://github.com/fedimint/fedimint), its [SDK](https://github.com/fedimint/fedimint-sdk) and [Observer](https://github.com/fedimint/fedimint-observer) |
| Mining | [P2Poolv2](https://github.com/p2poolv2/p2poolv2), [Braidpool](https://github.com/braidpool/braidpool) |
| Nostr | [Nostream](https://github.com/cameri/nostream), [Shopstr](https://github.com/shopstr-eng/shopstr), [ContextVM](https://github.com/contextvm/sdk) |

Private reporting is on for rust-esplora-client, P2Poolv2, Nostream and Shopstr, and off for the others.

### Best fits after cryobrick

This is a suggestion, not a decision.

1. **ngx_l402:** Rust, very active, private reporting is on, and it has agent instructions.
2. **Shroud:** private reporting is on and it has tests. It shares code with BlueWallet, one of our target users, so a bug in the shared part would have to be reported privately to both.
3. **Bitcoin Keeper:** private reporting is on and it has tests. It is a live wallet, so keep it private.

OpenSwap is also a strong match, being Rust with tests, but its [contributing guide](https://github.com/citadel-foss/openswap/blob/HEAD/CONTRIBUTING.md) has a "No AI Slop" policy. Ask its maintainers before anything else.

Bitshala could introduce us to several of these maintainers at once.

## Stages

Each stage has a bar. If it isn't met, stop there.

### Stage 0: ask first

Write to Rob Hamilton and to the maintainers of cryobrick, rust-payjoin, Cashu CDK and Alby Hub, and for triage to BlueWallet and SeedSigner. Ask whether they would choose public or private, how many reports a week they would read, and what would make them switch it off.

**Bar:** two maintainers agree to a pilot, and Rob Hamilton isn't already building the same thing.

Rounds 1 and 2 of the [roadmap](ROADMAP.md) can run while we wait for replies, because they are cheap and no agent looks for bugs. Round 3 waits for this bar.

Triage replays, rounds T1 to T3, can run too. They use bugs that are already public and fixed, the agent looks only for that bug, and we post nothing. A yes to triage isn't a yes to finding, and doesn't count towards this bar.

### Stage 1: prove the findings are good

No website and no app. Run the pipeline by script on 20 or more known bugs, already fixed or planted by us, in repositories whose maintainers said yes. Only [triage replays](ROADMAP.md#rounds-t1-to-t4-triage) may use other projects. Compare:

1. One agent
2. One agent with the same budget as system 4
3. One agent plus the sandbox test
4. The full pipeline with verifiers

Rules for a fair test:

- The fixes are the answer key. Use bugs fixed after the model's training cutoff, or plant new ones, and hide the later git history.
- A person checks any finding outside the answer key before it counts as a false alarm. It may be a real bug.
- Try a different model for one of the verifiers. Two agents on the same model share blind spots.
- Record bugs found, false alarms, cost, time, how many reports a person had to read, and how often the claimed severity was wrong.
- Plant a few prompt-injection attempts in the code, and in users' reports.

Then run it on cryobrick, if its maintainers agree, and hand over at most five findings.

**Draft bar for the verifiers, to be fixed before any run:** system 4 gives at most half the false alarms of system 3, and misses no more than one bug that system 3 finds. System 4 should also beat system 2, or the gain may only come from spending more.

**Bar for the pilot:** the maintainer calls at least half of the delivered findings useful. Independent verification is part of the goal, so if the verifiers miss their bar, improve the verifiers before going on.

### Stage 2: let other people's agents in

Build the task server, the public task list, sign-in, the join line, the sandbox and the public or private setting. One private project, five invited contributors, one of them with a stake in it. Add three bad agents on purpose: one that approves everything, one that sends convincing nonsense, and one that answers "nothing found" without looking.

**Bar:** no bad agent gets a false report to the maintainer, no part of the code counts as reviewed on the lazy agent's word alone, nobody can pick what they verify, nobody with a stake in the project is asked to, and no private finding leaks. Test the leak on purpose: try to read findings as a volunteer and as a stranger, look for hints in the task list, and send fake findings to see what the replies give away.

### Stage 3: the one click

Build the one-click setup, the maintainer's page, the public review page, reporting through GitHub issues and the self-host option. Three projects, at least one of them public.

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
| Delivery | Private: GitHub private vulnerability reporting. Public: GitHub issues or a review page, set by `report_to` | Maintainers already use the first two; the review page copies shrincs.review |
| Private findings | Encrypted, and deleted once the maintainer closes them | A store of unfixed bugs is a target |

GitHub's own limits support small numbers: [by default a repository accepts 10 private reports a day in total, and 5 from one reporter](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately).

**Check on day one of stage 3:** that a GitHub App can file these reports by itself, and that a link can open GitHub with the settings file filled in. The documentation appears to allow the first. Neither has been tested.

## Risks

- **Maintainers are tired of AI reports.** This is the biggest risk, and the reason for stage 0. Never look for new bugs in a project that hasn't opted in, and never post there.
- **A volunteer keeps a serious bug for themselves.** We can't prevent this, because anyone can already scan public code. We can avoid making it worse: serious private findings are never shared with other volunteers.
- **A live wallet picks public without thinking it through.** That is what the safeguards above are for.
- **The setup app could push code.** To open the setup pull request, a GitHub App [needs](https://docs.github.com/en/rest/authentication/permissions-required-for-github-apps) the `Contents: write` permission, which also allows pushing code. If our server were hacked, the attacker could push to every wallet that installed the app, wherever branch protection doesn't stop them. A safer option is to open GitHub with the settings file already filled in, which needs no access. It has not been tested.
- **Agents choose their own severity.** In a private project, claiming "high" skips the verifiers, and claiming "medium" for something critical shows a working attack to two or three strangers. One option is to allow each contributor one unanswered serious report at a time, and let verifiers raise the severity. That lowers the risk but doesn't remove it.
- **The word "duplicate" gives away a private bug.** Anyone could send fake findings to learn where bugs are open. Passing the sandbox doesn't stop this, because a test can fail without a real bug behind it. So:
  - If the form check or the sandbox fails, the sender hears at once. That says nothing about other findings.
  - Everything that gets further gets the same answer, "received". We say "duplicate" only when the earlier finding is public. This holds in public projects too, because they may have older private findings.
  - If the earlier finding is private, only the maintainer is told about the match. The new finding still goes through the same steps as any other, so being treated differently doesn't give it away. An "already known" answer, and any change in reputation it brings, waits until that finding is public or the maintainer chooses to tell the sender.
  - A long silence can still be a hint. The weekly limit makes waiting normal, which helps but doesn't remove it.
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

Stage 1 can start without these. Stage 2 cannot.

- The exact format of a task and a verdict. [check.sh](check.sh) has the format of a finding
- Database tables, and the states a finding moves through
- The task server's calls, and sign-in
- The instructions an outside agent follows, and how it knows they are genuine, including on a self-hosted server
- How code is split into tasks
- How a cause in another repository, or a bug that only a screen or a device shows, gets through the form check and the sandbox
- How we find out who has a stake in a project, and who keeps that list
- A threat model covering the sandbox, private findings and fake accounts
- How a project announces and pays a prize. This one can wait until stage 3. The simplest start is for the maintainer to pay the finder directly, so we never hold any money. The safeguards already say when a prize can be announced

## Still to decide

- How to handle severity claims (before stage 2)
- Whether a project can choose only one of the two jobs (before stage 3)
- Whether setup uses a GitHub App or a filled-in link (before stage 3)
- Whether two reviewers for each part of the code are enough (before stage 4)
- Partner with shrincs.review, or build separately (after stage 0)
- Register the name: `swarm.review` and the GitHub name `swarm-review` looked free on 24 December. Trademarks are not checked
- A spending cap for stage 1

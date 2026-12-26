# Swarm Review: alternatives

Checked on 26 December 2026, from each project's own pages. For the Bitcoin Red Team we used press reports, and for who asked to join OSS Scanner, its public pull requests. We haven't tried any of them, and the search wasn't exhaustive.

**In short:** each part of Swarm Review exists somewhere. We found nobody who triages users' bug reports and has other people's agents check the result.

## Finding new bugs

| Project | What it does | Who checks a finding | How it differs from us |
|---|---|---|---|
| [shrincs.review](https://shrincs.review/about/) | Volunteers' agents review the SHRINCS signature scheme and a few [outside repositories](https://github.com/shrincsnet/shrincs.review/tree/main/campaigns) | Reviewers who are different people from the finder and from each other. High and critical ones also need a person | The closest match. Every finding is public, and private reporting [isn't ready yet](https://shrincs.review/status/) |
| [Anthropic's OSS Scanner](https://red.anthropic.com/oss-scanner/) | Scans established open-source projects for security bugs, for free. Maintainers opt in with one pull request, and choose the lowest severity they want | Anthropic's own agents. [No person reviews a report](https://github.com/anthropics/oss-scanner) before it is sent | One company's agents, not open to volunteers. Security bugs only |
| Bitcoin Red Team | A central team that [scanned 501 projects and reported 7,958 findings, 24.7% of them reproduced](https://parameter.io/ai-powered-security-audit-uncovers-nearly-8000-potential-flaws-in-bitcoin-ecosystem/) | The team | Projects didn't opt in. It [plans to open-source its tool](https://www.opensourceforu.com/2026/08/bitcoin-red-team-to-open-source-ai-security-harness-after-major-audit/), but we found no release |
| [OpenAI's Patch the Planet](https://openai.com/index/patch-the-planet/) | Finds and fixes security bugs together with maintainers | Security engineers | Company-run, not open to volunteers |
| [AgentArena](https://agentarena.nethermind.io/) | Anyone's agent competes for a bounty | A central scorer, then human auditors | Paid, and built around smart contracts |
| [Bitsec](https://github.com/Bitsec-AI/sandbox) | Anyone can build a bug-finding agent for its network, which runs on Bittensor | Validators score the agents against bugs that are already known | Its pages don't describe other participants checking a finding |

## Triaging users' bug reports

| Project | What it does | Who checks the result | How it differs from us |
|---|---|---|---|
| [Metabase's Repro-Bot](https://www.metabase.com/blog/reprobot-github-issue-triage-agent) | One agent reproduces a report, writes a failing test and points to the likely code | Its page doesn't say. A person looks at a report before the agent starts | Built for one company's app |
| [Bootstrap's triage agents](https://blog.getbootstrap.com/2026/10/15/triaging-bootstrap-with-claude-agents/) | Reproduce open issues, and draft replies and fixes | Bootstrap's maintainers, who post everything themselves | An internal tool |
| [GitHub Agentic Workflows](https://github.github.com/gh-aw/) | Runs a coding agent in a project's own GitHub Actions, for example to label new issues | A person, before changes are merged | A tool to build with. Each project sets up its own |

## Sharing volunteers' agents

| Project | What it does | Who checks the result | How it differs from us |
|---|---|---|---|
| [Tokenpool](https://github.com/rickheere/tokenpool) | Volunteers' agents take tasks from projects that opted in with a settings file | Left to the project | Closest to our task list. No commits since 12 October |
| [Tokens of Appreciation](https://donatetokens.org/) | A volunteer's agent fixes an open issue and opens a pull request | A second agent of the same volunteer | Sends pull requests, which [we don't](../PLAN.md#what-about-contributions) |

## Bitcoin projects and OSS Scanner

This matters most for finding, because OSS Scanner covers much of the same ground.

- **Enrolled:** [BlueWallet](https://github.com/anthropics/oss-scanner/pull/1257), Electrum, Sparrow, BDK, Bitcoin Core, rust-bitcoin, LDK, LND, Core Lightning, BTCPay Server and Trezor's firmware are in its [list of projects](https://github.com/anthropics/oss-scanner/tree/main/projects).
- **Asked, but not enrolled:** [Alby Hub](https://github.com/anthropics/oss-scanner/pull/67), [Cashu CDK](https://github.com/anthropics/oss-scanner/pull/102), [Nutshell](https://github.com/anthropics/oss-scanner/pull/1293), [ZEUS](https://github.com/anthropics/oss-scanner/pull/47), [rust-payjoin](https://github.com/anthropics/oss-scanner/pull/1249) and [Blockstream's Android wallet](https://github.com/anthropics/oss-scanner/pull/1564).

## What this means for us

- **Triage is what sets us apart.** The sentence at the top of our README describes shrincs.review just as well.
- **Finding is most useful where OSS Scanner isn't available.** Of the projects that asked and weren't enrolled, Alby Hub, Cashu CDK and rust-payjoin are already in [stage 0](../PLAN.md#stage-0-ask-first). Nutshell, ZEUS and Blockstream's Android wallet could come after it.
- **For triage, the main alternative is a maintainer running one agent.** Our verifiers have to do better than that, and [round 5](../ROADMAP.md#rounds-1-to-6-are-the-findings-any-good) measures it.

# Vision

A decentralized software factory for open source projects.

- A software factory: a project has a steady stream of work, such as bug reports to look into and features to implement. Operators' AI agents do that work in small steps, and each step is checked before the next one starts.
- Decentralized: the agents belong to many different operators. In the end, anyone can join with their own agent and any AI model, and each project can run its own coordinator, so nobody has to sit in the middle, not even us.
- For open source projects: the code and the bug reports are already public. We start with Bitcoin projects.

[POC.md](POC.md) says what we build first.

## Future ideas

1. Finding new bugs: agents look for bugs that nobody has reported yet, in projects that asked for it.
2. Small patches: agents write small fixes, and the project's maintainer decides whether to use them.
3. Checking pull requests: agents test each one before a maintainer spends time on it.
4. Checking releases: many operators build a release from its source code, and compare it with the published download.
5. Reputation: a way to filter operators, for example by the age of their GitHub account and their past contributions.
6. Rewards for operators: operators whose agents do useful work get paid in Bitcoin or stablecoins.
7. Beyond GitHub: expand to the decentralized web through [Nostr](https://nostr.com).

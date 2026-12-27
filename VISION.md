# Swarm Review: vision

**A decentralized software factory for open source projects.**

## What that means

- **A software factory.** A project has a steady stream of work, such as bug reports to look into. AI agents do that work in small steps, and each step is checked before the next one starts.
- **Decentralized.** The agents belong to many different people. In the end, anyone can join with their own agent and any AI model, and each project can run its own server, so nobody has to sit in the middle, not even us.
- **For open source projects.** The code and the bug reports are already public. We start with Bitcoin wallets.

## What the factory makes

We add one kind of work at a time:

1. **Clear bug reports.** Users often file reports with little detail. Agents turn them into one clear report, with the cause and a test that shows the bug. This is all we do up to v1.
2. **New bugs,** in v2. Agents look for bugs that nobody has reported yet, in projects that asked for it.
3. **Small patches,** in v3.

## What never changes

- **Many agents check. A person decides.**
- **Nobody checks their own work,** and nobody picks whose work they check.
- **An agent's word is not proof.** A bug counts only when a test shows it.
- **The project's maintainers are in charge.** If they ask us to stop, we stop. The one thing we still do is tell them, privately, about a security problem we had already found.

Everything else can change as we learn. [POC.md](POC.md) says what we build first.

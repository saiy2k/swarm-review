# Swarm Review

**A decentralized multi-agent system with independent verification and human-in-the-loop approval.**

Many agents check. You decide. One-click agent review for Bitcoin projects.

Decentralized means that anyone can join with their own agent, and nobody checks their own work. Each project still has one server that hands out its tasks, so this is not a peer-to-peer network.

Swarm Review's main job is triage: turning the bug reports users have already filed into one clear report, with the cause and a failing test. Its second job is finding new bugs. Neither works from start to end yet.

This project is at an early stage. Read the [project plan](PLAN.md), the [roadmap](ROADMAP.md) and the [architecture](ARCHITECTURE.md).

So far two pieces work, and both jobs need them. They are one Rust program that uses Docker, and `cargo test` tries them on real bugs that are already fixed.

- `cargo run check IMAGE FINDING` checks that a finding has the right form: a real file and line, what goes wrong, a test, and what its failure looks like. Then it reproduces it. [findings/](findings) has five examples.
- `cargo run reproduce IMAGE PATCH COMMAND FAILURE` runs a finding's test in a container with no internet, and says whether it fails as claimed. If the project has its own tests, they must pass first.

## What is fixed and what is fluid

The sentence at the top is what this project is. How it's done is completely fluid.

Copying what shrincs.review did is just a start. The framework will keep evolving as it meets new requirements, challenges and solutions, always in line with that sentence.

## Credits

Swarm Review is inspired by [shrincs.review](https://shrincs.review), the open review of the SHRINCS signature scheme for Bitcoin. Thank you to:

- **Rob Hamilton** ([Rob1Ham](https://github.com/Rob1Ham)), who owns the project
- **Its other maintainers**, [portlandhodl](https://github.com/portlandhodl) and [nhamilton1](https://github.com/nhamilton1)
- **Its [contributors](https://github.com/shrincsnet/shrincs.review/graphs/contributors)**, who point their own agents at the work and check each other's findings

They showed that this works in public. Three ideas in our plan come directly from them: joining by pasting one line into an agent, having other people's agents check every finding, and leaving the final decision to a person.

None of their code is used here so far. If we reuse any, we will keep their MIT copyright notice with it.

Swarm Review is a separate project. The shrincs.review team has not endorsed it and is not responsible for it.

## License

[MIT](LICENSE)

# Swarm Review

A decentralized software factory for open source projects.

Many agents check. You decide.

Volunteers point their own AI agents at a project. Other people's agents check the results, and a person has the final say. The first job is to look into bug reports that users have already filed, and give the maintainers the cause and a test that shows the bug.

This project is at an early stage, and doesn't work from start to end yet. Read:

- [VISION.md](VISION.md): where this is going
- [POC.md](POC.md): what we build first, and the steps to v1
- [FLOW.md](FLOW.md): the PoC in three charts
- [ROADMAP.md](ROADMAP.md): the order we build it in
- [ARCHITECTURE.md](ARCHITECTURE.md): the whole system on one page
- [TECH-DESIGN.md](TECH-DESIGN.md): the details

So far two pieces work. They are one Rust program that uses Docker, and `cargo test` tries them on real bugs that are already fixed.

- `cargo run check IMAGE FINDING` checks that a finding has the right form: a real file and line, what goes wrong, a test, and what its failure looks like. Then it reproduces it. [findings/](findings) has five examples.
- `cargo run reproduce IMAGE PATCH COMMAND FAILURE [FIX]` runs a finding's test in a container with no internet, and says whether it fails as claimed, and whether it passes with the fix, if there is one. If the project has its own tests, they must pass first.

## What is fixed and what is fluid

The sentence at the top is what this project is. How it's done is completely fluid.

Copying what shrincs.review did is just a start. The framework will keep evolving as it meets new requirements, challenges and solutions, always in line with that sentence.

Three parts of the PoC don't fully match it. They are deliberate:

- We run the only server. From v1, a project's maintainers can run their own.
- At first, only our own agents check a finding. Other people's agents start in [round 9](ROADMAP.md#poc). Before that, we publish no results and send nothing to the real maintainers, except a serious security problem, which we report privately.
- It isn't open to everyone yet. Only people we trust take part in the PoC. [POC.md](POC.md#before-people-we-dont-know-join) says what has to work before anyone else can join.

## Credits

Swarm Review is inspired by [shrincs.review](https://shrincs.review), the open review of the SHRINCS signature scheme for Bitcoin. Thank you to:

- Rob Hamilton ([Rob1Ham](https://github.com/Rob1Ham)), who owns the project
- Its other maintainers, [portlandhodl](https://github.com/portlandhodl) and [nhamilton1](https://github.com/nhamilton1)
- Its [contributors](https://github.com/shrincsnet/shrincs.review/graphs/contributors), who point their own agents at the work and check each other's findings

They showed that this works in public. Three ideas in our plan come directly from them: joining by pasting one line into an agent, having other people's agents check findings, and leaving the final decision to a person.

None of their code is used here so far. If we reuse any, we will keep their MIT copyright notice with it.

Swarm Review is a separate project. The shrincs.review team has not endorsed it and is not responsible for it.

## License

[MIT](LICENSE)

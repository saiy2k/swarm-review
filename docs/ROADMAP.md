# Roadmap

[POC.md](POC.md) says what the PoC is. This page says in what order we build it.

## PoC

We build one small piece, try it on a real project, and only then start the next. Apart from some old bugs that we test on, the PoC is only about BlueWallet. [TECH-DESIGN.md](TECH-DESIGN.md#how-we-try-each-milestone) has the details.

| Milestone | What we build | State |
|---|---|---|
| Before 1 | The [runner](GLOSSARY.md), and the check that a finding has the right format | Done |
| 1. Finder | `JOIN.md` and `join/bluewallet.md`, for an agent that finds bugs. It gets one of three reports, finds the cause, writes a test, runs it in Docker and hands in a finding | Done |
| 2. Disprover | The same for a [disprover](GLOSSARY.md). It gets right answers and wrong ones. Two disprovers checked each of eight answers, four right and four wrong, and all 16 verdicts were right. They never disagreed, so we swapped one verdict, only in the count, to force a tie. Without a third disprover, that leaves 7 of the 8 answers settled correctly and one open. With one, all 8 are settled correctly | Done |
| Measure | The other answers, such as `ALREADY_FIXED`, for both agents. Then, before we build the coordinator, we run both on 25 old BlueWallet reports and count the mistakes. 12 are real bugs. The other 13 are not: 3 are `ALREADY_FIXED`, 4 are `WORKS_AS_INTENDED`, 3 are `NOT_REPRODUCED`, and 3 are feature requests or questions. We also add a bad finder that sends false reports on purpose. [The bar](TECH-DESIGN.md#how-we-try-each-milestone) says how many mistakes are allowed. The list of reports and their right answers is not in this repository, so that the agents can't see it | Reports and bar decided. Both agents have the other answers |
| 3. Coordinator | A coordinator with a database, which gives both agents their work on BlueWallet's open issues | |
| 4. Online | The coordinator and the runner each get a machine, and friends take part. They sign in with GitHub, and we share the link only with them. We also build the page on our site for approved answers without a finding | |

Until milestone 3, we use old bugs that are already fixed, so we know the right answer. Until milestone 4, everything runs on our own computer.

Milestone 3 is the biggest, so we build it in this order:

1. The coordinator and its database, with about ten open issues
2. The maintainer agent, and a way for us to approve or reject an answer
3. Our fork of BlueWallet, which the coordinator keeps in sync. Until then, we use the main repository's code, which is the same. `JOIN.md` and `join/bluewallet.md` stay in this repository, so that the fork is an exact copy
4. All of BlueWallet's open issues, and new ones as users file them

Nothing goes to BlueWallet's maintainers before milestone 4 is done, except [a serious security problem](POC.md#security-problems). Then we post the first triage comments on bug reports.

## The order in a chart

Green is done, and a thick border means started. Orange is public.

```mermaid
flowchart TD
    subgraph old["On old bugs that are already fixed"]
        direction LR
        B["Runner and format check"]:::done --> M1["1. Finder"]:::done --> M2["2. Disprover"]:::done --> ME["Measure"]
    end
    subgraph kept["On today's reports, kept to ourselves"]
        direction LR
        M3["3. Coordinator"] --> M4["4. Online, with friends"]
    end
    C["First comments on bug reports"]:::public
    B2["Beta: real projects can opt in"]
    O["Open to everyone"]
    V1["v1"]
    old -- "the bar for measuring is met" --> kept
    kept -- "the bar of milestone 4 is met" --> C
    C -- "BlueWallet's maintainers call at least half of them useful" --> B2
    B2 -- "the four protections work" --> O --> V1

    classDef done fill:#1a7f37,stroke:#1a7f37,color:#ffffff
    classDef started stroke-width:4px
    classDef public fill:#ff8a3d,stroke:#c2410c,color:#1f2328
```

## After the PoC

1. [The beta](POC.md#beta), where real projects can opt in. Still only friends take part. Hiding security problems from other operators is built here.
2. Open to everyone: the rest of the protections that must work [before people we don't know join](POC.md#before-people-we-dont-know-join). Once they work, we share the link on Twitter.
3. [v1](POC.md#v1)

## Future works

Small things that don't need a milestone of their own:

- Write the script that makes a release. It puts `finding.schema.json` into that release's `triage.md` and `disprove.md`, so that an agent reads one prompt.
- Run a project's own tests once more if they fail, before we say `COULDNT_RUN`. BlueWallet's failed in one of 20 runs, and passed when we ran them again.
- Download the videos attached to a report too, and give them to the agent as they are. How it watches them is up to the model.
- Before we give the PoC to friends, at milestone 3 or 4, take out of `fetch` the code for GitHub's older picture addresses (`ATTACHED_BEFORE` in `src/pictures.rs`). On 30 December 2026, 46 of BlueWallet's 401 open issues still had pictures there, so check that first.

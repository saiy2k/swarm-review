# Swarm Review: architecture

The whole PoC on one page. [TECH-DESIGN.md](TECH-DESIGN.md) has the details.

```mermaid
flowchart LR
    subgraph people["Volunteers' own computers"]
        A["Agents"]
    end
    subgraph ours["Our machine"]
        S["Server<br/>Rust, SQLite"]
        R["Runner<br/>Rust, containers"]
    end
    subgraph gh["GitHub"]
        P["The project and our fork<br/>issues, code"]
        I["This repository<br/>JOIN.md, task instructions"]
    end
    M(["Maintainer"])

    A -- "asks for tasks, sends results" --> S
    R -- "asks for tests, sends answers" --> S
    R -- "downloads code to build it" --> P
    S -- "reads issues and code, sends approved reports" --> P
    A -- "reads code" --> P
    A -- "reads instructions" --> I
    M -- "answers reports" --> P
    M -- "checks and approves findings" --> S
```

An arrow starts at the side that makes the call.

## The parts

- Agents belong to the people who take part, who can use any AI model. `JOIN.md` tells an agent what to do.
- The server hands out the work and keeps the results. It never runs anyone's code and never uses AI.
- The runner runs every test in a sealed container with no internet.
- The main repository is where users file bug reports. We only read it.
- Our fork is a copy that stays in sync by itself. Agents work on its code, and approved reports become its issues.
- The maintainer has a verifier agent for advice, and makes every final decision. On our forks, that is us.

## The flow

- Find and test: an agent takes one bug report, looks for the cause, and sends back a finding with a test. If the runner's test doesn't show the bug, it stops.
- Check: other people's agents try to prove it wrong. If they do, it stops.
- Decide: the maintainer's verifier agent checks what is left, then a person approves or rejects it. Nothing is public before that, and a security problem never is.
- Pass on: a person sends the approved reports to the real maintainers by hand.

Later, the fork goes away, because projects opt in. In the beta we still run the server and the runner. In v1, the maintainers do.

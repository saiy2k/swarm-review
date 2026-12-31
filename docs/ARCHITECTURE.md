# Swarm Review: architecture

The whole PoC on one page. [SPEC.md](SPEC.md) has the rules, and [TECH-DESIGN.md](TECH-DESIGN.md) says how we build it. For now, this architecture is only for triage.

```mermaid
flowchart LR
    subgraph people["Operators' own computers"]
        A["Agents"]
    end
    subgraph ours["Our two machines"]
        S["Coordinator<br/>Rust, SQLite"]
        R["Runner<br/>Rust, containers"]
    end
    subgraph gh["GitHub"]
        P["The project and our fork<br/>issues, code"]
        I["This repository<br/>JOIN.md, join files,<br/>task instructions"]
    end
    M(["Maintainer"])

    A -- "asks for tasks, sends results" --> S
    R -- "asks for tests, sends answers" --> S
    R -- "downloads code to build it" --> P
    S -- "reads issues and code, syncs our fork" --> P
    A -- "reads code" --> P
    A -- "reads instructions" --> I
    M -- "posts approved reports" --> P
    M -- "checks and approves findings" --> S
```

An arrow starts at the side that makes the call.

## The parts

[GLOSSARY.md](GLOSSARY.md) says what the agents, the coordinator, the runner and the maintainer do. The rest:

- The main repository is where the app's own users file bug reports. Approved reports become triage comments on the user's original report, with the evidence and the steps to reproduce the bug.
- Our fork is a copy that stays in sync by itself. Agents and the runner work on its code.
- In the PoC, we act as the maintainer of our fork.

## The flow

- Find and test: an agent takes one bug report. It looks for the cause, and sends back a finding with a test that it has tried on the operator's computer, or another answer, such as that the bug is already fixed. If the test doesn't show the bug on our runner and the agent doesn't correct it, the finding stops.
- Check: two other operators' agents try to prove the answer wrong, whatever it is, and a third decides if they disagree. If an answer stops, the report gets another try with a new agent. If it isn't settled after three full tries (find, test, check), in the PoC we will decide what to tell the maintainers.
- Decide: the maintainer agent checks the findings that weren't disproved, then the maintainer approves or rejects them. The maintainer also looks at any other answers that we would publish or send. Nothing is public before that, and a security problem never is.
- Post: we post the approved report by hand, as a triage comment. An answer without a finding, such as that the bug is already fixed, goes on our site. If the report is still open, we also post it as a triage comment. A security problem goes to the real maintainers privately instead, and a serious one doesn't wait for the other steps.

Later, for projects that opt in, the fork goes away. In the beta we still run the coordinator, the runner and the maintainer agent. In v1, maintainers can run the coordinator and the runner themselves.

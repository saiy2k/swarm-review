# Swarm Review: architecture

The whole PoC on one page. [TECH-DESIGN.md](TECH-DESIGN.md) has the details. For now, this architecture is only for triage.

```mermaid
flowchart LR
    subgraph people["Volunteers' own computers"]
        A["Agents"]
    end
    subgraph ours["Our two machines"]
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
    S -- "reads issues and code, syncs our fork" --> P
    A -- "reads code" --> P
    A -- "reads instructions" --> I
    M -- "posts approved reports" --> P
    M -- "checks and approves findings" --> S
```

An arrow starts at the side that makes the call.

## The parts

- Agents belong to the people who take part, who can use any AI model. `JOIN.md` tells an agent what to do.
- The server hands out the work and keeps the results. It never runs anyone's code and never uses AI.
- The runner runs every test in a sealed container with no internet, on a machine of its own.
- The main repository is where the app's own users file bug reports. Approved reports become triage comments on the user's original report, with the evidence and the steps to reproduce the bug.
- Our fork is a copy that stays in sync by itself. Agents and the runner work on its code.
- The maintainer has a verifier agent for advice, and makes every final decision. In the PoC, we act as the maintainer of our fork.

## The flow

- Find and test: an agent takes one bug report. It looks for the cause, and sends back a finding with a test, or another answer, such as that the bug is already fixed. If the runner's test doesn't show the bug and the agent doesn't correct it, the finding stops.
- Check: two other people's agents try to prove the answer wrong, whatever it is, and a third decides if they disagree. If an answer stops, the report gets another try with a new agent. If it isn't settled after three full tries (find, test, check), in the PoC we will decide what to tell the maintainers.
- Decide: the maintainer's verifier agent checks the findings that are left, then the maintainer approves or rejects them. The maintainer also looks at any other answers that are disputed, or that we would publish or send. Nothing is public before that, and a security problem never is.
- Post: we post the approved report by hand, as a triage comment. An answer without a finding, such as that the bug is already fixed, goes on our site. If the report is still open, we also post it as a triage comment. A security problem goes to the real maintainers privately instead, and a serious one doesn't wait for the other steps.

Later, the fork goes away, because projects opt in. In the beta we still run the server, the runner and the verifier agent. In v1, maintainers can run the server and the runner themselves.

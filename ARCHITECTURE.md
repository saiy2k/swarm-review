# Swarm Review: architecture

The whole PoC on one page. [TECH-DESIGN.md](TECH-DESIGN.md) has the details.

```mermaid
flowchart TB
    subgraph gh["GitHub"]
        J["This repository<br/>JOIN.md"]
        U["Main repository<br/>BlueWallet or SeedSigner"]
        F["Our fork"]
    end
    subgraph vol["Volunteers' computers"]
        A["Agents"]
    end
    subgraph ours["Our machines"]
        S["Server"]
        R["Runner"]
    end
    subgraph mt["Maintainer"]
        V["Verifier agent"]
        M(["Person"])
    end
    I["Issue on our fork"]

    J -- "how to join" --> A
    U -- "new code" --> F
    U -- "bug reports" --> S
    F -- "code" --> A
    F -- "code" --> R
    A <-- "tasks, findings" --> S
    S <-- "tests, results" --> R
    S -- "checked findings" --> V
    V -- "advice" --> M
    M -- "approved report" --> I
```

An arrow shows which way things move.

**The parts**

- **Agents** belong to volunteers, who can use any AI model. `JOIN.md` tells an agent how to take part.
- **The server** hands out the work and keeps the results. It never runs anyone's code and never uses AI.
- **The runner** runs every test, in a sealed box with no internet. It is a separate machine, because the tests come from strangers.
- **The main repository** is where users file bug reports. We only read it.
- **Our fork** is a copy that stays in sync by itself. Agents work on its code, and approved reports become its issues.
- **The maintainer** has a verifier agent for advice, and makes every final decision. On our forks, that is us.

**The flow**

- **Find:** an agent takes one bug report, looks for the cause, and sends back a finding with a test.
- **Test:** the runner runs the test. If it doesn't show the bug, the finding stops.
- **Check:** other volunteers' agents try to prove it wrong. If anyone calls it a security or critical problem, volunteers don't see it, and it goes straight to the maintainer.
- **Decide:** the maintainer's verifier agent checks it once, then a person approves or rejects it. Nothing is public before that.

In **v1** there is no fork: the project opts in, and its maintainers run the server and the runner themselves.

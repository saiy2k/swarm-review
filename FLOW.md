# Flow charts

The PoC in three charts. [POC.md](POC.md) explains the steps, and where a chart disagrees with it, POC.md is right.

Orange is public. Nothing gets there before a person approves it.

## What we build, in order

[ROADMAP.md](ROADMAP.md#poc) says what each round builds. Green is done, and a thick border means started.

```mermaid
flowchart TD
    subgraph old["On old bugs that are already fixed"]
        direction LR
        R1["1. Reproduce"]:::done --> R2["2. Describe"]:::done --> R3["3a. Find"]:::started --> R4["4. Disprove"] --> R5["5. Measure"]
    end
    subgraph kept["On today's reports, kept to ourselves"]
        direction LR
        R6["6. First live reports"] --> R7["7. Share the work"] --> R8["8. Join"] --> R9["9. Check each other"]
    end
    C["First comments on users' reports"]:::public
    old -- "few enough false alarms" --> kept
    kept -- "two people checked every finding" --> C

    classDef done fill:#1a7f37,stroke:#1a7f37,color:#ffffff
    classDef started stroke-width:4px
    classDef public fill:#ff8a3d,stroke:#c2410c,color:#1f2328
```

## How each step can end

The numbers are the steps in POC.md. This is how it works once friends take part. Until round 8, everything runs on our own computer, and until round 9, only our own agents check a finding.

```mermaid
flowchart TD
    F["4. Find<br/>a friend's agent, on their own computer"]
    D["Check the form<br/>our server"]
    R["5. Reproduce<br/>our runner"]
    V["6. Disprove<br/>two other friends' agents, and a third if they disagree"]
    A["7. Advise<br/>our own agent"]
    P["8. Decide<br/>one of us"]
    T["Test once more, on the newest code<br/>our runner"]
    C(["8. One of us posts a comment on the user's report"]):::public
    S(["On our site, once a second agent agrees and a person approves"]):::public
    N(["Nothing is posted, once a second agent agrees"])
    W(["Rests until something new is posted on it"])
    M(["A person tells the maintainers privately"])
    X(["Finding closed"])

    F -- "a finding" --> D
    D -- "right" --> R
    R -- "fails as claimed" --> V
    V -- "stands, or still disputed" --> A
    A -- "advice" --> P
    P -- "approved, and room in the limits" --> T
    T -- "still fails, or can't run" --> C

    F -- "already fixed, works as intended, or couldn't reproduce" --> S
    F -- "only a question or a feature request" --> N
    F -- "three answers, and no two match" --> W
    D -- "refused" --> F
    R -- "bug not shown" --> F
    V -- "disproved" --> X
    P -- "rejected" --> X
    T -- "no longer fails" --> X
    P -- "security problem" --> M

    classDef public fill:#ff8a3d,stroke:#c2410c,color:#1f2328
```

A finding that is refused, or whose test doesn't show the bug, stops unless its sender corrects it. If an agent runs out of time, the report goes to another one.

A serious security problem can go to the maintainers from any step, without waiting for the others. If they ask us to stop, we stop at any step.

## What happens to a user's report

On GitHub, the report stays open with nothing from us until `Delivered`. Closing it is up to the project's maintainers: `Closed` means only that our finding is closed.

```mermaid
stateDiagram-v2
    state "Looked into" as Looked
    state "Set aside" as Aside
    state "Rests until a new post" as Rests

    [*] --> Filed
    Filed --> Looked: an agent takes it
    Looked --> Tested: a finding
    Tested --> Looked: bug not shown
    Tested --> Verifying: fails as claimed
    Verifying --> Waiting: stands, or still disputed
    Waiting --> Delivered: approved, and room in the limits
    Delivered --> Closed: answered

    Looked --> Aside: a question or a feature request
    Looked --> Answered: nothing new to fix
    Looked --> Rests: no two answers match
    Rests --> Looked
    Verifying --> Closed: disproved
    Waiting --> Closed: rejected, or no longer fails

    classDef public fill:#ff8a3d,stroke:#c2410c,color:#1f2328
    class Delivered, Answered public
```

`Verifying`, `Waiting`, `Delivered` and `Closed` are [states of a finding](TECH-DESIGN.md#states). The others only describe where the report is.

Not decided yet: whether another agent tries a report after its finding is disproved or rejected. Round 7 needs the answer.

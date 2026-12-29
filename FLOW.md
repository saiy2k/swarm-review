# Flow charts

The PoC in three charts. [POC.md](POC.md) explains the steps, and where a chart disagrees with it, POC.md is right.

Orange is public. Nothing gets there before a person approves it, and nothing about a security problem ever does.

## What we build, in order

[ROADMAP.md](ROADMAP.md#poc) says what each milestone builds. [TECH-DESIGN.md](TECH-DESIGN.md#how-we-try-each-milestone) has the bars in full. Green is done, and a thick border means started.

```mermaid
flowchart TD
    subgraph old["On old bugs that are already fixed"]
        direction LR
        B["Runner and form check"]:::done --> M1["1. Finder"]:::started --> M2["2. Disprover"] --> ME["Measure"]
    end
    subgraph kept["On today's reports, kept to ourselves"]
        direction LR
        M3["3. Server"] --> M4["4. Online, with friends"]
    end
    C["First comments on users' reports"]:::public
    old -- "the bar for measuring is met" --> kept
    kept -- "the bar of milestone 4 is met" --> C

    classDef done fill:#1a7f37,stroke:#1a7f37,color:#ffffff
    classDef started stroke-width:4px
    classDef public fill:#ff8a3d,stroke:#c2410c,color:#1f2328
```

## How each step can end

The numbers are the steps in POC.md. This is how it works once friends take part. Until milestone 4, everything runs on our own computer, and only our own agents take part.

```mermaid
flowchart TD
    F["4. Find<br/>a friend's agent, on their own computer"]
    D["Check the form<br/>our program, without AI"]
    R["5. Reproduce<br/>our runner"]
    V["6. Disprove<br/>two other friends' agents, and a third if they disagree"]
    A["7. Advise<br/>our own agent"]
    P["8. Decide<br/>one of us"]
    T["Test once more, on the newest code<br/>our runner"]
    C(["8. One of us posts a comment on the user's report"]):::public
    E["Answer dropped"]
    S(["On our site, once a person approves"]):::public
    N(["Nothing is posted"])
    M1(["One of us approves it and tells the maintainers privately"])
    M2(["A person tells the maintainers privately"])
    X(["Closed"])

    F -- "a finding" --> D
    D -- "right" --> R
    R -- "fails as claimed" --> V
    F -- "any other answer" --> V
    V -- "a finding that stands, or is still disputed" --> A
    A -- "advice" --> P
    P -- "a finding, approved, and room in the limits" --> T
    T -- "still fails, or can't run" --> C

    V -- "already fixed, works as intended, or couldn't reproduce" --> S
    S -- "the report is still open, and room in the limits" --> C
    V -- "no finding, but a security problem" --> M1
    V -- "only a question or a feature request" --> N
    D -- "refused" --> F
    R -- "bug not shown" --> F
    F -- "a finding not corrected in time" --> E
    V -- "disproved" --> E
    E -- "a new try, with a new finder" --> F
    E -- "after three failed tries, or if too few people are left" --> P
    P -- "no answer left, approved, and room in the limits" --> C
    P -- "no answer left, approved, room in the limits, and a security problem" --> M2
    P -- "rejected" --> X
    T -- "no longer fails" --> X
    T -- "still fails, or can't run, for a security problem" --> M2

    classDef public fill:#ff8a3d,stroke:#c2410c,color:#1f2328
```

A finding that is refused, or whose test doesn't show the bug, goes back to its finder, who can correct it, or give another answer, until the task runs out of time. After that, it counts as a try. If the agent in step 4 runs out of time without a finding, the report goes to another one, and that doesn't count. In both charts, an answer without a finding that is still disputed goes the same way as one that stands, but a person always decides first.

A serious security problem can go to the maintainers from any step, without waiting for the others, and a critical one doesn't wait for the weekly limit. If they ask us to stop, we stop at any step. We still tell them once about a security problem that is approved or serious.

## What happens to a user's report

On GitHub, the report stays open with nothing from us until we post a comment. A security problem never gets one. Closing it is up to the project's maintainers: `Closed` means only that we are done with it.

```mermaid
stateDiagram-v2
    state "Looked into" as Looked
    state "Set aside" as Aside
    state "Told privately" as Private
    state "Answer dropped" as Dropped

    [*] --> Filed
    Filed --> Looked: an agent takes it
    Looked --> Tested: a finding
    Tested --> Looked: bug not shown
    Tested --> Verifying: fails as claimed
    Looked --> Verifying: any other answer
    Verifying --> Waiting: a finding that stands, or is still disputed
    Waiting --> Delivered: approved, and room in the limits
    Delivered --> Closed: the maintainers reply

    Verifying --> Aside: only a question or a feature request
    Verifying --> Answered: another answer stands, and a person approves
    Answered --> Delivered: the report is still open, and room in the limits
    Verifying --> Private: another answer stands, a person approves, and it is a security problem
    Verifying --> Dropped: disproved
    Looked --> Dropped: a finding not corrected in time
    Dropped --> Looked: a new finder takes it
    Dropped --> Waiting: after three failed tries, or if too few people are left
    Waiting --> Private: approved, room in the limits, and a security problem
    Waiting --> Closed: rejected, or no longer fails

    classDef public fill:#ff8a3d,stroke:#c2410c,color:#1f2328
    class Delivered, Answered public
```

A report that is set aside, couldn't be reproduced or wasn't settled in three tries is looked into again when someone other than us posts something new on it.

`Verifying`, `Waiting`, `Delivered` and `Closed` are [states of a finding](TECH-DESIGN.md#states). Here, a report without a finding can be in them too. The others only describe where the report is. There, a finding that is told privately is `Delivered` too, and closes when the maintainers reply.

Not decided yet: whether another agent tries a report after a person rejects an answer to it. Milestone 3 needs the answer.

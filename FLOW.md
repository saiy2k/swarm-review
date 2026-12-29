# Flow charts

The PoC in two charts. The first also shows what comes after it. [POC.md](POC.md) explains the steps, and where a chart disagrees with it, POC.md is right.

Orange is public. Nothing gets there before we approve it, and nothing about a security problem ever does.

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
        M3["3. Coordinator"] --> M4["4. Online, with friends"]
    end
    C["First comments on users' reports"]:::public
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

## How each step can end

The numbers are the steps in POC.md. This is how it works once friends take part. Until milestone 4, everything runs on our own computer, and only our own agents take part.

```mermaid
flowchart TD
    subgraph Legend
        direction LR
        L1["Operator's agent"]:::operator
        L2["Our coordinator and system"]:::ours
        L3(["Public"]):::public
        L1 ~~~ L2 ~~~ L3
    end
    Legend ~~~ F

    F["4. Find"]:::operator
    D["Check the form"]:::ours
    R["5. Reproduce"]:::ours
    V["6. Disprove<br/>two agents, and a third if they disagree"]:::operator
    A["7. Advise"]:::ours
    P["8. We decide"]
    T["Test once more, on the newest code"]:::ours
    C(["8. We post a comment on the user's report"]):::public
    E["Answer dropped"]
    S(["On our site, once we approve"]):::public
    N(["Nothing is posted"])
    M1(["We approve it and tell the maintainers privately"])
    M2(["We tell the maintainers privately"])
    X(["Closed"])

    F -- "FOUND" --> D
    D -- "ACCEPTED" --> R
    R -- "FAILS_AS_CLAIMED" --> V
    F -- "ALREADY_FIXED, WORKS_AS_INTENDED, NOT_REPRODUCED or NOT_A_BUG" --> V
    V -- "FOUND, and STANDS" --> A
    A -- "advice" --> P
    P -- "a finding, approved, and under the limits or about a security problem" --> T
    T -- "FAILS_AS_CLAIMED, or COULDNT_RUN" ---> C

    V -- "ALREADY_FIXED, WORKS_AS_INTENDED or NOT_REPRODUCED, and STANDS" --> S
    S -- "the report is still open, and under the limits" --> C
    V -- "ALREADY_FIXED, WORKS_AS_INTENDED, NOT_REPRODUCED or NOT_A_BUG, for a security problem, and STANDS" --> M1
    V -- "NOT_A_BUG, and STANDS" --> N
    D -- "REFUSED" --> F
    R -- "DOESNT_FAIL, or COULDNT_RUN" --> F
    F -- "TIMED_OUT, with a finding not corrected" --> E
    V -- "DISPROVED" --> E
    E -- "a new try, with a new finder" --> F
    E -- "after three failed tries, or if too few people are left" --> P
    P -- "no answer left, approved, and under the limits" --> C
    P -- "no answer left, approved, and a security problem" --> M2
    P -- "rejected" --> X
    T -- "DOESNT_FAIL" --> X
    T -- "FAILS_AS_CLAIMED, or COULDNT_RUN, for a security problem" ---> M2

    classDef public fill:#ff8a3d,stroke:#c2410c,color:#1f2328
    classDef operator fill:#a5d8ff,stroke:#1971c2,color:#1f2328
    classDef ours fill:#b2f2bb,stroke:#2f9e44,color:#1f2328
```

| Step | How it can end |
|---|---|
| Finder | `FOUND`, `ALREADY_FIXED`, `WORKS_AS_INTENDED`, `NOT_REPRODUCED`, `NOT_A_BUG`, `TIMED_OUT` |
| Form check | `ACCEPTED`, `REFUSED` |
| Runner | `FAILS_AS_CLAIMED`, `DOESNT_FAIL`, `COULDNT_RUN` |
| Disprover | `STANDS`, `DISPROVED` |

Finder:

- `FOUND`: the agent found the cause, and wrote a test that shows the bug.
- `ALREADY_FIXED`: the bug was real, but a newer commit or release has fixed it.
- `WORKS_AS_INTENDED`: what the user reported does happen, but the app is meant to do that.
- `NOT_REPRODUCED`: the agent couldn't make the problem happen, so we don't know whether there is a bug. We say what was tried, and ask for what is missing.
- `NOT_A_BUG`: the report is only a question or a feature request. We post nothing.
- `TIMED_OUT`: the agent's time for the task ran out. If it handed in no finding, the report is given out again, and it doesn't count as a try.

Form check:

- `ACCEPTED`: the finding has the right form, so its test can run.
- `REFUSED`: the finding has the wrong form, and goes back to the finder.

Runner:

- `FAILS_AS_CLAIMED`: the test fails in the way the finder said, so it shows the bug. If the finding has a fix and the test doesn't pass with it, the finding goes back to the finder.
- `DOESNT_FAIL`: the test passes, so it doesn't show the bug.
- `COULDNT_RUN`: the test was stopped, or failed in some other way, so it tells us nothing.

Disprover:

- `STANDS`: the answer couldn't be proved wrong.
- `DISPROVED`: the answer was proved wrong, so we drop it.

A serious security problem can go to the maintainers from any step, without waiting for the others. [TECH-DESIGN.md](TECH-DESIGN.md#the-real-projects) says what the limits are. We post a second comment on a report only if it brings a finding or a different answer. The weekly limit doesn't apply to any security problem. If they ask us to stop, we stop at any step. We still tell them once about a security problem that is approved or serious.

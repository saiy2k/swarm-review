# Swarm Review: flow charts

Two pictures of the plan: the path of one finding, and the order we build things in. Where they disagree with [PLAN.md](PLAN.md) or [ROADMAP.md](ROADMAP.md), those are right.

## The path of one finding

The steps run down the middle. Where a finding can stop, an arrow leaves to the right.

```mermaid
block-beta
    %% Four columns: the skip, the steps, room for the labels, and where a finding stops.
    %% The empty rows make room for the arrows.
    columns 4
    space find["Find<br/>rounds 3a and F1"] space:2
    space:4
    space form["Check the form<br/>rounds 2, 3a and 7"] space refused(["Refused, and the sender is told"])
    space:4
    space reproduce["Reproduce<br/>rounds 1, 2, 3a, 3c and 8"] space stops(["Stops, and the sender is told"])
    space:4
    space duplicates["Look for duplicates<br/>round 7"] space:2
    space:4
    skip["Private finding"] verify["Verify<br/>rounds 4 and 9"] space dropped(["Dropped and logged"])
    space:4
    space deliver["Deliver<br/>rounds 6, F3, 9 and 11"] space:2
    space:4
    space decide["Decide<br/>rounds 6, F3 and 11"] space:2

    find --> form
    form -- "passes" --> reproduce
    form -- "evidence missing, wrong line, or no failure described" --> refused
    reproduce -- "fails as claimed" --> duplicates
    reproduce -- "doesn't fail, or couldn't run" --> stops
    duplicates --> verify
    verify -- "not disproved" --> deliver
    verify -- "disproved" --> dropped
    deliver --> decide
    duplicates -.-> skip
    skip -.-> deliver
    style skip fill:none,stroke-dasharray:4
```

| Step | What happens | Built in |
|---|---|---|
| **Find** | An agent takes one small task: a user's bug report, or a part of the code. It returns a finding with a failing test, or says why there is none | Round 3a for a report, F1 for the code |
| **Check the form** | Code refuses a finding with missing evidence, a wrong line number, or no description of the failure | Round 2. Round 3a adds fields, and 7 moves it into the server |
| **Reproduce** | The test runs in a sandbox with no internet. Only "fails as claimed" lets the finding go on | Round 1. Round 2 runs the project's own tests first, 3a checks the cause with the finding's fix, if it has one, 3c runs a test on a screen, and 8 moves the sandbox to its own machine |
| **Look for duplicates** | The finding is compared with earlier ones. The sender hears about a match only if the earlier one is public | Round 7 |
| **Verify** | Two agents run by other people try to disprove it, and a third breaks a tie | Round 4 with our own agents, 9 with volunteers |
| **Deliver** | The maintainer gets it, up to their weekly limit | Rounds 6 and F3 by hand, 9 for private reports, also by hand, 11 automatically, except by email and to projects that haven't agreed to it |
| **Decide** | The maintainer marks it useful, already known, intended or wrong | Rounds 6 and F3 by hand, 11 with one-word answers |

A user's bug report joins this path at Find. Before that, an agent guesses which reports are the same bug (round 3b).

The dotted arrows are for private findings. Once one fails as claimed, it skips Verify, so volunteers are never shown a working attack on live software.

## The order we build in

```mermaid
flowchart LR
    subgraph one["Stage 1, for triage: are the findings any good?"]
        direction TB
        r1["1. Reproduce"] --> r2["2. Describe"] --> r3["3. Find from a report"] --> r4["4. Disprove"] --> r5{{"5. Measure"}} --> r6{{"6. First live reports<br/>waits for stage 0"}}
    end
    subgraph find["Stage 1 again, for finding new bugs"]
        direction TB
        f1["F1. Find in the code<br/>waits for stage 0"] --> f2{{"F2. Measure again"}} --> f3{{"F3. First live project"}}
    end
    subgraph two["Stages 2 and 3: open it to other people"]
        direction TB
        r7["7. Share the work"] --> r8["8. Join"] --> r9{{"9. Check each other"}} --> r10["10. One click"] --> r11{{"11. Run by itself"}}
    end
    one --> two
    one -- "after round 5" --> find --> two
```

The six-sided boxes are gates: if the bar isn't met, we stop there. The finding rounds start after round 5's gate, without waiting for round 6. Triage goes on to round 7 without waiting for them, and finding joins it after F3. The [roadmap](ROADMAP.md#the-rounds) describes each round.

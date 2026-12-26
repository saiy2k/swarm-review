# Swarm Review: flow charts

Two pictures of the plan. The first follows one finding through the system. The second shows the order we build things in.

[PLAN.md](PLAN.md) and [ROADMAP.md](ROADMAP.md) hold the details, and each step below links to the part that describes it. Where this page disagrees with them, they are right.

## The path of one finding

The steps run down the middle. Where a finding can stop, an arrow leaves to the right.

```mermaid
block-beta
    %% Four columns: the skip, the steps, room for the labels, and where a finding stops.
    %% The empty rows make room for the arrows.
    columns 4
    space find["Find<br/>rounds 3 and T1"] space:2
    space:4
    space form["Check the form<br/>round 2"] space refused(["Refused, and the sender is told"])
    space:4
    space reproduce["Reproduce<br/>rounds 1, 2 and 8"] space stops(["Stops, and the sender is told"])
    space:4
    space duplicates["Look for duplicates<br/>no round yet"] space:2
    space:4
    skip["Private finding"] verify["Verify<br/>rounds 4 and 9"] space dropped(["Dropped and logged"])
    space:4
    space deliver["Deliver<br/>rounds 6, 9 and 11"] space:2
    space:4
    space decide["Decide<br/>rounds 6 and 11"] space:2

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

| Step | What happens | Built in | Described in |
|---|---|---|---|
| **Find** | An agent takes one small task: a part of the code, or a user's bug report. It returns a finding with a failing test, or says why there is none | [Round 3][early] for the code, [round T1][triage] for a report | [How it works][how], for the volunteer and for a user's report |
| **Check the form** | Code refuses a finding with missing evidence, a wrong line number, or no description of the failure | [Round 2][early] | [How it works][how], step 1 for a finding |
| **Reproduce** | The finding's test runs in a sandbox with no internet. Only "fails as claimed" lets the finding go on | [Round 1][early]. [Round 2][early] runs the project's own tests first, and [round 8][late] moves the sandbox to its own machine | [How it works][how], step 2 |
| **Look for duplicates** | The finding is compared with earlier ones. The sender hears about a match only if the earlier finding is public. If it is private, only the maintainer is told | No round yet | [How it works][how], step 2, and [Risks][risks] |
| **Verify** | Two agents run by other people try to disprove it, and a third breaks a tie | [Round 4][early] with our own agents, [round 9][late] with volunteers | [How it works][how], step 3 |
| **Deliver** | The maintainer gets it, up to their weekly limit | [Round 6][early] by hand, [round 9][late] for private reports, [round 11][late] automatically | [How it works][how], step 4 |
| **Decide** | The maintainer marks it useful, already known, intended or wrong | [Round 6][early] by hand, [round 11][late] with one-word answers | [How it works][how], step 5 |

A user's bug report joins this path at Find, and then takes the same steps. Before Find, an agent guesses which reports are the same bug. [How it works][how] describes this, and the few differences, for a user's report. [Round T2][triage] builds the grouping, T3 lets Reproduce run a test on a screen, and T4 is the first live run, by hand.

The dotted arrows on the left are for private findings. Once one fails as claimed, it skips Verify, so volunteers are never shown a working attack on live software. In a private project, only high and critical ones skip it.

The other rounds build what surrounds this path. Round 5 measures it, round 7 hands out the tasks, and round 10 is the setup page.

## The order we build in

```mermaid
flowchart LR
    subgraph one["Stage 1: are the findings any good?"]
        direction TB
        r1["1. Reproduce"] --> r2["2. Describe"] --> r3["3. Find<br/>waits for stage 0"] --> r4["4. Disprove"] --> r5{{"5. Measure"}} --> r6{{"6. First live project"}}
    end
    subgraph two["Stages 2 and 3: open it to other people"]
        direction TB
        r7["7. Share the work"] --> r8["8. Join"] --> r9{{"9. Check each other"}} --> r10["10. One click"] --> r11{{"11. Run by itself"}}
    end
    one --> two
```

The six-sided boxes are gates: if the bar isn't met, we stop there. Round 3 waits for the bar of [stage 0][s0]: two maintainers agree to a pilot, and Rob Hamilton isn't already building the same thing. One of the two must be cryobrick, and there must be a spending cap for AI use.

The triage rounds, T1 to T4, are in the [roadmap][triage], not in this chart.

| Round | What it builds | Described in |
|---|---|---|
| **1. Reproduce** | Runs one finding's test in a sandbox and gives one of three answers | [Roadmap][early], [stage 1][s1] |
| **2. Describe** | The format of a finding, and the form check | [Roadmap][early], [stage 1][s1] |
| **3. Find** | Gives one small task to one agent and saves what it returns | [Roadmap][early], [stage 1][s1] |
| **4. Disprove** | Two agents try to disprove a finding, and a third breaks a tie | [Roadmap][early], [stage 1][s1] |
| **5. Measure** (gate) | Runs everything on 20 or more known bugs and compares four systems | [Roadmap][early], [stage 1][s1] |
| **6. First live project** (gate) | No new module. One full run on today's code of cryobrick, by hand | [Roadmap][early], [stage 1][s1] |
| **7. Share the work** | The task server, and a public list of the parts of the code that need review | [Roadmap][late], [stage 2][s2] |
| **8. Join** | Sign-in and the one-line invitation, with the sandbox on its own machine | [Roadmap][late], [stage 2][s2] |
| **9. Check each other** (gate) | Verifying by volunteers, with our server choosing who verifies what, and private reports | [Roadmap][late], [stage 2][s2] |
| **10. One click** | The setup page for maintainers | [Roadmap][late], [stage 3][s3] |
| **11. Run by itself** (gate) | Automatic reports, one-word answers and public pages | [Roadmap][late], [stage 3][s3] |

[how]: PLAN.md#how-it-works
[risks]: PLAN.md#risks
[early]: ROADMAP.md#rounds-1-to-6-are-the-findings-any-good
[triage]: ROADMAP.md#rounds-t1-to-t4-triage
[late]: ROADMAP.md#rounds-7-to-11-open-it-to-other-people
[s0]: PLAN.md#stage-0-ask-first
[s1]: PLAN.md#stage-1-prove-the-findings-are-good
[s2]: PLAN.md#stage-2-let-other-peoples-agents-in
[s3]: PLAN.md#stage-3-the-one-click

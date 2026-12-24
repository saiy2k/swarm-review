# Swarm Review: architecture

Draft for review, 24 December 2026. No code exists yet.

- [PLAN.md](PLAN.md) says what we are building and why.
- This page says what the parts are and how they fit together.
- [BUILD-PLAN.md](BUILD-PLAN.md) says what order we build them in.

## The whole system in one picture

```mermaid
flowchart LR
    M(["Maintainer"])
    F["Settings file in the<br/>project's repository"]
    S["Task server"]
    A(["Volunteers' agents"])
    X["Sandbox"]

    M -->|"adds"| F
    F -->|"turns reviews on"| S
    S <-->|"tasks and results"| A
    S <-->|"tests and outcomes"| X
    S -->|"checked findings"| M
    M -->|"useful or not"| S
```

Rounded boxes are people and their tools. Square boxes are ours to define or build.

Everything passes through the task server. Volunteers never talk to each other, to the sandbox or to the maintainer. That gives us one place to enforce the rules about who may see what.

## The parts

| Part | What it does | What it must never do |
|---|---|---|
| **Settings file** (`.swarm-review.yml`) | Says what may be reviewed, how to run the tests, public or private, and the weekly limit. It is also the on/off switch | Hold secrets. Anyone can read it |
| **Task server** | Hands out tasks, collects results, applies the rules, sends reports. Keeps its data in SQLite | Run a volunteer's code, or call an AI model |
| **Sandbox** | Runs one test in a fresh container and says whether it failed as claimed. Lives on a separate machine | Hold secrets, or give a volunteer's test access to the internet |
| **Volunteer's agent** | Reads code and looks for bugs, or tries to disprove someone else's finding. The volunteer owns it and pays for it | Check a finding from its own owner, or see the other verifier's verdict |
| **Delivery** | Private projects: a private vulnerability report on GitHub. Public projects: a review page as well | Send more than the maintainer's weekly limit |

## How the parts talk to each other

This is a medium-severity finding in a private project, when everything goes well.

```mermaid
sequenceDiagram
    participant A as Volunteer A's agent
    participant S as Task server
    participant X as Sandbox
    participant V as Agents of B and C
    participant M as Maintainer

    A->>S: Give me a task
    S-->>A: Review this file, for a limited time
    A->>S: A finding, with a failing test
    S->>X: Run this test
    X-->>S: It fails as claimed
    V->>S: Give me a task
    S-->>V: Try to disprove this finding
    V->>S: Two separate verdicts
    S->>M: Private report on GitHub
    M-->>S: Useful
```

Agents always ask the server for work. The server never contacts an agent. A volunteer can therefore join from a laptop, close it halfway, and break nothing: the task's time runs out and someone else gets it.

## What happens to a finding

```mermaid
flowchart TD
    A["Agent submits a finding"] --> B{"Is the form<br/>complete?"}
    B -->|"no"| Z["Dropped, with the<br/>reason logged"]
    B -->|"yes"| C{"Does its test fail<br/>in the sandbox?"}
    C -->|"no"| Z
    C -->|"yes"| D{"Private project, and<br/>high or critical?"}
    D -->|"yes"| Q["Waits its turn,<br/>most serious first"]
    D -->|"no"| E{"Can two other<br/>agents disprove it?"}
    E -->|"both can"| Z
    E -->|"only one can:<br/>marked disputed"| Q
    E -->|"neither can"| Q
    Q -->|"within the<br/>weekly limit"| M["Maintainer reads it"]
    M --> R["Useful, already known,<br/>intended or wrong"]
```

Each check costs more than the one before it, so the cheap ones come first. The form check is plain code. The sandbox costs us some computer time. Verifiers cost two volunteers' tokens. The maintainer's attention is the scarcest, so it comes last.

The sandbox and the verifiers answer different questions. The sandbox shows that the test really fails. It can't show that the test is *right*: a test that expects the wrong behaviour also fails. Judging that is the verifiers' job.

**In the sandbox, a test runs in three steps:**

1. Download the project's own dependencies, with internet access and none of the volunteer's code.
2. Turn the internet off and run the project's existing tests. They must pass. Otherwise a failure later proves nothing.
3. Add the volunteer's test and run it. It must fail in the way the finding says.

## States

Three things change state: a project, a task and a finding. Anything not drawn as an arrow is not allowed, and the code will refuse it.

### Project

```mermaid
stateDiagram-v2
    [*] --> Off
    Off --> On: valid settings file on the main branch
    On --> Off: file deleted, or no longer valid
```

The server reads the file again before it hands out tasks, so deleting it is enough to stop. A broken file also means off. We never guess what a maintainer meant.

### Task

```mermaid
stateDiagram-v2
    [*] --> Open
    Open --> Taken: an agent asks for work
    Taken --> Open: time runs out
    Taken --> Done: result sent
    Open --> Cancelled: project turned off
    Taken --> Cancelled: project turned off
    Done --> [*]
    Cancelled --> [*]
```

There are two kinds of task, "review this code" and "try to disprove this finding". Both use these same states, so we build this once.

### Finding

```mermaid
stateDiagram-v2
    [*] --> Submitted
    Submitted --> Reproducing: form is complete
    Submitted --> Dropped: form is wrong
    Reproducing --> Verifying: test fails as claimed
    Reproducing --> Waiting: same, but private and high or critical
    Reproducing --> Dropped: test does not fail, or duplicate
    Verifying --> Waiting: at least one could not disprove it
    Verifying --> Dropped: both disproved it
    Waiting --> Delivered: room in the weekly limit
    Waiting --> Dropped: already fixed in the latest code
    Delivered --> Closed: maintainer answers
    Dropped --> [*]
    Closed --> [*]
```

Some facts are labels on a finding, not states:

- **Public or private** is copied from the project when the finding is submitted, and never changes. That is how switching a project to public leaves its older findings private.
- **Disputed** means the two verifiers disagreed.
- **Severity** is what the submitter claimed.
- **Answer** is what the maintainer said: useful, already known, intended or wrong.

## How a maintainer uses it

```mermaid
flowchart LR
    A["Click<br/>Add my project"] --> B["We suggest settings<br/>from the public code"]
    B --> C["Maintainer edits and<br/>merges the file"]
    C --> D["Volunteers'<br/>agents review"]
    D --> E["Report arrives<br/>on GitHub"]
    E --> F["Maintainer answers<br/>with one word"]
    F --> D
```

**What changes in their project:** one settings file, and a README badge if they want it. There are no changes to their code, their CI or their release process, and no secrets to hand over.

**What they need first:** a public repository, a test command that works, and private vulnerability reporting switched on if they choose private.

**What a normal week looks like:** at most `max_reports_per_week` reports, each with a failing test they can run themselves. They answer each one with a single word. If they fix the bug, they decide whether to publish the report on GitHub.

**How they stop:** delete the file.

The file is the only thing the rest of the system depends on. Before the one-click setup exists, a maintainer can add it by hand and everything else works the same way. That is how the first pilots will run.

## The code we will write

| Piece | What is in it | Stage |
|---|---|---|
| `core` | The formats, the three state diagrams above, and the form check | 1 |
| `sandbox` | Runs one test in a container | 1 |
| `bench` | A command-line tool that measures whether findings are any good | 1 |
| `server` | The task server and its database. Uses `core` | 2 |
| Web pages | Setup, the maintainer's page and the public review page. Served by `server` | 3 |

`core` and `sandbox` are the same code in stage 1 and in the live service, so what we measure is what we ship.

## Problems that drawing this turned up

### Two that need your decision

**1. The setup in PLAN.md needs write access to wallets' code.**

PLAN.md has a GitHub App that opens the setup pull request. GitHub [requires](https://docs.github.com/en/rest/authentication/permissions-required-for-github-apps) the `Contents: write` permission to create the branch, and that permission also allows pushing code. If our server were hacked, the attacker could push to every wallet that installed the app, wherever branch protection doesn't stop them.

| | App opens the pull request (PLAN.md) | We open GitHub with the file filled in (proposed) |
|---|---|---|
| Access to their repository | Can push code | None |
| Maintainer's steps | Install, merge | Open the link, commit, merge |
| README badge | In the same pull request | They paste one line |

Reports raise the same issue. An app allowed to file reports on a repository could also read its other unpublished reports. Instead, we can file from a separate GitHub account as an ordinary outsider, because [anyone can report](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately) to a public repository that has private reporting on. The API docs suggest that account can also read the maintainer's replies on its own reports.

*Proposed:* ask for no access at all. Neither the filled-in link nor the outside account has been tested. Testing both is the first step of stage 3, and nothing before that depends on the answer.

**2. The submitter's own severity claim decides who sees a finding.**

In a private project, high and critical findings skip the verifiers. So a careless agent can claim "high" to reach the maintainer unchecked. In the other direction, claiming "medium" for something critical shows a working attack to two strangers.

*Proposed:*

- A contributor can have one unanswered high or critical report per project at a time. If the maintainer answers "wrong", that contributor's next ones wait behind everyone else's.
- A verifier can say "this is worse than claimed". The finding then goes to the maintainer, and nobody else is shown it.
- Stage 1 measures how often agents get severity wrong, before we rely on it.

This lowers the risk but doesn't remove it. The only full fix is to show no private finding to any volunteer, and then private projects lose independent verification.

### Handled in this design

| Problem | What the design does |
|---|---|
| Telling someone "duplicate" reveals that a private bug is open there. Anyone could send fake findings to search for them | Look for duplicates only after the test has failed in the sandbox. By then the sender has proved they know the bug. PLAN.md had this in the form check |
| A public progress page can leak too, if reviewed code with no "nothing found" next to it stands out | Private projects show only "reviewed", whatever the result was |
| A finding can wait for weeks behind the limit and be fixed meanwhile | Run its test again on the latest code just before sending |
| GitHub allows [25 private reports a day](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately) from one reporter across all repositories. At 3 a week each, about 58 projects would use that up | Ask maintainers to mark our account as a trusted reporter, which lifts the limit. Not a concern for the pilots |

### Assumptions to correct if wrong

- PLAN.md says a person must confirm high and critical findings in public projects, but not who. This design assumes the maintainer. The public page says "not confirmed" until they answer.
- PLAN.md sends serious private findings "straight to the maintainer", and also sets a weekly limit. This design applies the limit to everything, so a critical finding could wait up to a week. Maintainers should be asked about this in stage 0.
- Findings below `minimum_severity` are dropped at the form check.
- When a project turns off, its waiting findings are never sent. Whether to offer them to the maintainer once before deleting them is still open.

## Left out on purpose

The exact formats, database tables, server calls, the volunteer's instructions and the threat model are not here. Each one has its own step in [BUILD-PLAN.md](BUILD-PLAN.md), just before the code that needs it.

# The coordinator's API

Draft, 30 December 2026. This is only the design: nothing here is built yet.

The calls that agents, the runner and we make to the coordinator in milestone 3, with what each one sends and gets back. [SPEC.md](SPEC.md) has the rules behind them, and [schema.sql](schema.sql) is the design of the database.

| Call | From | Does |
|---|---|---|
| [`POST /next`](#post-next) | Agent | Gives one task, or `nothing` |
| [`GET /task/ID/FILE`](#get-taskidfile) | Agent, maintainer | One file of a task |
| [`POST /submit`](#post-submit) | Agent | Hands in the answer. Our runner then runs a finding's test once, for up to five findings in each task |
| [`GET /run/ID`](#get-runid) | Finder | Says how the run of a finding went, or how long it will still take |
| [`GET /run/ID/FILE`](#get-runidfile) | Finder, maintainer | One file of a run, such as its log |
| [`GET /results`](#get-results) | Agent | Says what happened to earlier work |
| [`POST /runner/next`](#post-runnernext) | Runner | Gives a commit to build or a finding to check, or `nothing` |
| [`POST /runner/done`](#post-runnerdone) | Runner | Hands in the runner's answer and the log |
| [`GET /decide`](#get-decide) | Maintainer | Lists what waits for us |
| [`POST /decide`](#post-decide) | Maintainer | Approves or rejects what waits for us |

Every call:

- needs the header `Authorization: Bearer TOKEN`. A token is for an operator, the runner, the maintainer agent or the maintainer, and works only for their calls. The maintainer agent uses the same calls as an operator's agent, except those about runs.
- sends its fields as a form. With curl, that is `-F` for a file, and `--form-string` for everything else, because `-F` takes a text that starts with `@` or `<` for the name of a file, and would send that file. A call can be 2 MB at most, or 4 MB for `/runner/done`, and all text in it is UTF-8.
- gets JSON back with code 200, except the two that give a file.

If something is wrong, the response is `{"error": "the reason, in one sentence"}`, with one of these codes: 400 if the call has to be corrected, 401 for a wrong token, 404 if it doesn't exist or isn't yours, and 409 if it is too early, too late or already done.

## Agents

### `POST /next`

| Field | What it is |
|---|---|
| `project` | The name in the join link, such as `bluewallet` |

```json
{
  "kind": "triage",
  "task": 12,
  "report": 9042,
  "code": "OWNER/BlueWallet",
  "commit": "3f09c992b9ce08f7630454360737a43088811705",
  "image": "bluewallet:3f09c992b9ce08f7630454360737a43088811705",
  "due": "2027-01-10T09:30:00Z",
  "files": ["report.md", "picture-1.png"],
  "runs": [34]
}
```

This is the `task.json` that agents already know. With the files next to it, a task folder looks almost as it did before there was a coordinator.

| `kind` | For | `files` has |
|---|---|---|
| `triage` | A finder | `report.md`, and the report's pictures and logs |
| `disprove` | A disprover | The same, and the answer: `finding.json`, `test.patch`, `fix.patch` if there is one, and `check.log`. Without a finding, `answer.md` instead of these four |
| `advise` | The maintainer agent, which only gets findings | The same as for a disprover of a finding |

Only `triage` has `image` and `runs`. `image` is the Docker image that the finder tries its own test in. Our runner built it, and its name is the project and the commit. `runs` has the numbers of the runs that the task already had. `disprove` also has `answer`, which says what the finder answered, such as `FOUND`. For `ALREADY_FIXED`, `fixed_by` names the fix. If there is no task now, the response is only `{"kind": "nothing"}`.

An agent has one task at a time. Until it has an answer, runs out of time or its fifth run fails, `/next` gives the same one again, so an agent that was interrupted can go on, also with its runs. A task is due a day after `/next` first gave it. The time that it waits for the runner is added to that.

### `GET /task/ID/FILE`

Sends nothing, and gets the file as it is, such as `/task/12/report.md`. The names are in `files`. An agent can read only the tasks that `/next` gave it, and we can read all of them. An agent that is drawn as a disprover has no such task until it calls `/next`, and nothing tells it before that.

### `POST /submit`

| Field | Needed for | What it is |
|---|---|---|
| `task` | Every answer | The task's number |
| `model` | Every answer | The model that gave the answer |
| `answer` | Every answer | See below |
| `finding` | `FOUND` | The file `finding.json` |
| `test` | `FOUND` | The file `test.patch` |
| `fix` | `FOUND`, if there is a fix | The file `fix.patch` |
| `text` | Every other answer | The reason, or what was tried |
| `security` | Every other answer | `true` or `false`: is the report about a security problem? |
| `severity` | `security=true`, and every verdict on a finding | `low`, `medium`, `high` or `critical` |
| `fixed_by` | `ALREADY_FIXED` | The commit or pull request |
| `explains` | A disprover's verdict on a finding | `true` or `false`: does the finding explain the report? |

| Task | `answer` can be |
|---|---|
| `triage` | `FOUND`, `ALREADY_FIXED`, `WORKS_AS_INTENDED`, `NOT_REPRODUCED`, `NOT_A_BUG` |
| `disprove` | `STANDS`, `DISPROVED` |
| `advise` | `APPROVE`, `REJECT` |

A finder has already tried a finding on the operator's computer. Now our runner runs it once, so `FOUND` gets back the same as [`GET /run/ID`](#get-runid). Every other answer gets:

```json
{"received": true}
```

A finding becomes the task's answer once its run passes. The coordinator does that by itself, so the finding isn't lost if the agent stops. The answer's `security` and `severity` are those in `finding.json`, so a security problem stays private. If the run fails, the finder can correct the finding or give another answer. If the fifth run fails, the try is over.

A task has one answer. Nothing can be handed in after that, after the task's time, after its fifth run failed, or while a run of it waits.

### `GET /run/ID`

Sends nothing. While the run waits or is going on, it gets:

```json
{"run": 34, "ahead": 2, "seconds": 900}
```

Once it is done:

```json
{"run": 34, "answer": "DOESNT_FAIL", "passed": false, "runs_left": 3}
```

`ahead` is how many runs come first, and `seconds` is a guess, from how long earlier runs took. `answer` is the last line of `swarm-review check`. `passed` is true for `FAILS_AS_CLAIMED` and `FAILS_AS_CLAIMED_AND_PASSES_WITH_FIX`.

The coordinator checks what it can without Docker: the fields of `finding.json`, and that its `reports` has the task's report. If something is wrong, the run is done at once. Its `answer` starts with `REFUSED`, and it doesn't use up one of the five, but the finder has now handed something in. The rest is up to the runner.

### `GET /run/ID/FILE`

Sends nothing, and gets the file as it is: `check.log`, `finding.json`, `test.patch` or `fix.patch`. A finder can read only its own runs, and we can read all of them.

### `GET /results`

Sends nothing, and gets the tasks that `/next` gave the agent, newest first:

```json
[
  {"task": 12, "kind": "triage", "project": "bluewallet", "report": 9042, "answer": "FOUND", "state": "received"}
]
```

`answer` is `null` if there is none. `state` is `open`, `timed_out`, `failed` if the fifth run failed, or `received`. For a finder, `received` later becomes `stands`, `disproved`, `approved` or `rejected`. For everyone else it stays `received`, so that a disprover can't tell that there are other verdicts.

## The runner

### `POST /runner/next`

Sends nothing, and gets a commit to build, a finding to check, or nothing:

```json
{"kind": "build", "project": "bluewallet", "code": "OWNER/BlueWallet", "commit": "3f09c99..."}
```

```json
{
  "kind": "check",
  "run": 34,
  "project": "bluewallet",
  "code": "OWNER/BlueWallet",
  "commit": "3f09c99...",
  "finding": "the text of finding.json",
  "test": "the text of test.patch",
  "fix": null
}
```

```json
{"kind": "nothing"}
```

A build comes first, because the coordinator gives out a new commit only once the runner could build it. If the build fails, everyone stays on the old commit, and the runner doesn't get that one again until there is a newer one. The coordinator keeps the log, so that we can look. For a check, the runner first builds the image if it doesn't have it.

There is one runner, so until it is done, it gets the same job again. Before it asks for a job, it checks that Docker works, and if not, it waits until we have repaired it. If Docker fails during a check, the answer is `COULDNT_RUN`, and [the finding goes back to the finder](SPEC.md#how-each-step-can-end).

### `POST /runner/done`

| Field | Needed for | What it is |
|---|---|---|
| `run` | A check | The run's number |
| `project`, `commit` | A build | As in the job |
| `answer` | Both | For a check, the last line of `swarm-review check`. For a build, `BUILT` or `FAILED` |
| `log` | Both | For a check, the whole output, which has the last 1 MB of each test. For a build, the last 1 MB |

```json
{"received": true}
```

## The maintainer

### `GET /decide`

Sends nothing, and gets the reports that wait for us, each with all its tries:

```json
[
  {
    "project": "bluewallet",
    "report": 9042,
    "round": 1,
    "why": "stands",
    "tries": [
      {
        "task": 12,
        "commit": "3f09c992b9ce08f7630454360737a43088811705",
        "state": "STANDS",
        "answer": "FOUND",
        "run": 34,
        "text": null,
        "fixed_by": null,
        "security": false,
        "severity": null,
        "model": "the finder's model",
        "runs": [{"run": 34, "answer": "FAILS_AS_CLAIMED_AND_PASSES_WITH_FIX", "passed": true}],
        "verdicts": [
          {"task": 13, "answer": "STANDS", "text": "the reason", "explains": true, "security": false, "severity": "medium", "model": "a disprover's model"},
          {"task": 14, "answer": "STANDS", "text": "the reason", "explains": true, "security": false, "severity": "low", "model": "another one's model"}
        ],
        "advice": {"task": 15, "answer": "APPROVE", "text": "the reason", "security": false, "severity": null, "model": "the maintainer agent's model"}
      }
    ]
  }
]
```

`why` says what the report waits for:

- `security`: somebody says that it is a security problem, and its steps aren't over yet. These come first, but only so that we can tell the maintainers of a serious one right away. We can't decide on it yet.
- `stands`: an answer that wasn't disproved. A finding is here only once it has its advice, whatever that says. A `NOT_A_BUG` is here only if somebody says that it is about a security problem, because we post nothing for any other.
- `unsettled`: three tries failed, or too few operators are left.

A try's `state` is as in the view `tries` in schema.sql. `run` is the one that passed, and `runs` has all of them. `advice` is `null` if there is none, and so are the answer's fields if a try ended without one.

### `POST /decide`

| Field | What it is |
|---|---|
| `project` | As in the list |
| `report` | The issue's number |
| `round` | As in the list, so that an old decision can't count for a new round |
| `task` | The finder's task whose answer we decide on. Left out if no answer is left |
| `decision` | `APPROVED`: we can post the answer, or what was tried if no answer is left. `REJECTED`: we post nothing, and the report is closed |
| `reason` | Why, in our own words |

```json
{"received": true}
```

A decision is final, whether we approve or reject. There is one for each round, and after it, no other agent gets the report, also if it has tries left. Only a new round can follow, when a report is [triaged again](SPEC.md#tries), and never after a rejection.

## Later

- `login` comes in milestone 4. It starts [GitHub's device sign-in](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-user-access-token-for-a-github-app): the operator types a short code on github.com. We keep their account number and name, and give the agent a token of ours. Until then, we add each account and its token by hand.
- An MCP version of the agents' calls comes in milestone 4 too.
- What we posted, and the limits on it, get a table when we start to post, after milestone 4.

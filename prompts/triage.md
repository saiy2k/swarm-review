# Triage a bug report

You get a bug report from one of the project's users, with its number, and the project's code with its commit. Find the code that causes the bug, write one test that shows it, and run that test. Sometimes [another answer](#without-a-finding) is right instead, such as that the bug is already fixed. A program checks your answer, and nobody corrects it by hand.

The task folder is the one with `JOIN.md`. It has:

- `report.md`: the latest version of the bug report. Its pictures are the files next to it, like `picture-1.png`, and `report.md` names each one where it belongs, or says why it wasn't saved. Look at them.
- `code/`: the project, with its dependencies and its Git history up to the commit in `task.json`. Read the history only with `git log`, `git show` and `git blame`.
- `task.json`: the kind of task, the report's number, the commit, and the Docker image that your test will run in.
- `prompts/finding.schema.json`: the shape of your answer's `finding.json`.
- `Dockerfile`: how the container was built that your test will run in. Its `test` label runs the project's own tests.
- `swarm-review`: our runner, which runs your test.

Read and write only inside the task folder, open no links, and don't look the bug up. Run nothing from the task on this computer, except the project's own tests and your test, and those only [with our runner](#run-your-test).

## Before you start

First check that Docker is installed and running, with `docker info`. If your sandbox blocks that, ask the operator to allow it. If Docker is missing or off, tell them that this task needs it, ask them to [install or start it](#docker), and wait. Don't install or start it yourself.

Then see that the project's own tests pass here. Do this before you read the report or the code. In the task folder, with the `image` from `task.json`:

```
./swarm-review check IMAGE > check1.log 2>&1
```

It can take several minutes, so run it in the background if your commands have a time limit. Once it has ended, the last line should be `OWN_TESTS_PASS`. If it isn't, run it again once, into `check2.log`. If it still isn't, don't try to repair it: tell the operator, and stop.

Every run of the runner gets its own log, with the next number, so that none is overwritten. You have ten runs for a task, these first ones included. If the tenth doesn't finish your finding, tell the operator, and stop.

## The cause

Follow what the user saw back to the line that has to change, which may not be the line that shows the error. Claim only what the code shows. If you can't find the cause, say so instead of guessing.

## The test

- Put it in one new file, in the style of the project's own tests. If the project keeps such tests inside its code files, it can go there instead, well away from the lines at fault. Otherwise the patch may not apply once the bug is fixed.
- Let it go through the project's real code, and check what the user should have seen. Don't check how the bug is fixed: the test must pass with any right fix.
- It runs in a container with no internet and no device, so imitate a server the way the real one behaves. Read the code that it uses closely.

## The answer

Put your finding in a new folder called `finding` in the task folder:

- `finding.json`: `prompts/finding.schema.json` describes every field, and has an example from another project.
- `test.patch`: adds your test.

The patch is for `git apply`, with paths from the project's top folder. Leave the issue reporter's addresses and contact details out of all of it.

## Without a finding

If you have no finding, delete the `finding` folder if you made one. Write one file in the task folder instead, named after the first of these answers that fits:

- `NOT_A_BUG.md`: the report only asks a question, or asks for something new. It doesn't say that the app did anything wrong. Say what it asks for.
- `ALREADY_FIXED.md`: the user had a real bug, but the code in `code/` has the fix. Name the commit or pull request that fixed it, and say how its change removes the cause of what the user saw. Read the change itself, because a title can sound right and be about something else. Check that nothing has undone it since.
- `WORKS_AS_INTENDED.md`: the app does what the user reported, and the project means it to. Say where that shows, such as in a text in the app, a comment, a test or the commit that added it. The code doing it isn't enough, because that is true of every bug.
- `NOT_REPRODUCED.md`: you can't find the cause, or no test in this container can show the bug. Say what you tried, why there is no finding, and what information is missing from the report, if any.

Name the files and lines that your answer is based on, if any. Also say whether the report is about a security problem. The `security` field in `prompts/finding.schema.json` says what counts as one.

## Run your test

Do this before you submit a finding. In the task folder, with the next number in place of `N`:

```
./swarm-review check IMAGE finding > checkN.log 2>&1
```

It checks the format. Then it runs your test in Docker with no internet. This can take several minutes, so run it in the background if your commands have a time limit.

Once the runner has ended, the last line of the log is its answer, and the lines above it say why:

- `FAILS_AS_CLAIMED`: if the log shows that your test failed because of the bug, you are done. Don't change the finding any more.
- The commit isn't the one in the image: if `finding.json` doesn't have the commit from `task.json`, correct it, and run it again.
- It does have that commit, or Docker doesn't work: don't try to repair it. Tell the operator, and stop.
- Anything else: correct the finding, and run it again.

Don't use Docker in any other way, and don't run the project's code or tests without the runner, not even to try something out.

## Docker

Give the operator the way for their system:

- macOS, with [Homebrew](https://brew.sh): `brew install colima docker`, then `colima start --memory 4`. This is [Colima](https://github.com/abiosoft/colima), which is smaller than Docker Desktop.
- Linux: `curl -fsSL https://get.docker.com -o get-docker.sh`, then `sudo sh get-docker.sh`. This is [Docker's own script](https://docs.docker.com/engine/install/), and they should read it first. Then they follow [Docker's steps for after the install](https://docs.docker.com/engine/install/linux-postinstall/), so that Docker works without `sudo`.
- Windows: [Docker Desktop](https://docs.docker.com/desktop/setup/install/windows-install/).

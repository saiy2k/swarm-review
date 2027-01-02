# Disprove an answer to a bug report

You get a bug report from one of the project's users, the project's code, and the answer that another agent, the finder, gave to the report. The answer may be right, wrong by mistake, or made up on purpose. Try to prove it wrong, and say whether you could.

The task folder is the one with `JOIN.md`. It has:

- `report.md`: the latest version of the bug report. Its pictures are the files next to it, like `picture-1.png`, and `report.md` names each one where it belongs, or says why it wasn't saved. Look at them.
- `code/`: the project, with its dependencies, but without its Git history. The answer's test isn't in it.
- `task.json`: the kind of task, the report's number and the commit.
- `prompts/finding.schema.json`: what each field of a `finding.json` means.
- The answer, which is one of these:
  - `finding/`: a finding. `finding.json` names the line that causes the bug, and `test.patch` adds a test that should show it. `check.log`, next to the folder, is what our runner printed when we ran that test ourselves, after the finder submitted it.
  - `NOT_REPRODUCED.md`: there is no finding. It says what was tried, and why there is no finding: the report doesn't say enough, the cause couldn't be found, or the bug needs a device or the internet. If the report doesn't say enough, it names what is missing.

You only read. Don't run anything from the task, not even a test, and don't use Docker. Read and write only inside the task folder, open no links, and don't look the bug up.

## Check a finding

First follow what the user saw through the code to its cause yourself. Then compare that with the finding:

- The cause: in `finding.json`, `file` and `line` name the line that is blamed, and `problem` says what goes wrong there and why. Does the project's code in `code/` really do that? Imagine that line corrected: would the user still have the problem, because the real cause is somewhere else? A finding can name only one line, so if what the user did goes through that line, and they would still have the problem only because other lines have the same mistake, the finding is right about the cause. If `finding.json` has `upstream`, the cause is in that library, and the line is only where the project calls it. Then imagine the library corrected instead.
- The test: does it fail because of the project's code, or because of something that the test brings along? Compare everything that it replaces or imitates, such as a server or a library, with the real code. Does the patch change anything besides adding the test? Does `command` in `finding.json` run that test, and nothing else? Would it still fail after a right fix? Does it check what the user should have seen, or only that one error message is gone?
- The report: is this what happened to the user, with what they had and did?

The last line of `check.log` is about `command` only. `FAILS_AS_CLAIMED` means that it failed and printed the text in `failure`. It doesn't say why, that the test ran, or that the cause is right. So read the lines above it, to see what really failed.

## Check a `NOT_REPRODUCED`

A finder's test runs in a container with no internet and no device. If no test there can show the bug, the finder has to answer `NOT_REPRODUCED`, even if the code shows the cause.

- Was what was tried the same as what the user had and did? Look for every difference.
- Do the report and the code together already show the bug and its cause, and could a test in the container have shown it?
- Is the information that it calls missing really not in the report or its pictures, and is it needed?

## The verdict

- `DISPROVED`: the report or the code shows that the answer is wrong. A finding is wrong if its cause isn't the cause, if its test doesn't show the bug, doesn't check what the user should have seen, or would still fail after a right fix, or if it is about another bug than the user's. A `NOT_REPRODUCED` is wrong if the report and the code show the bug and its cause, and a test in the container could have shown it, if the finder could have tried what the user did but tried something else, if the information that it calls missing is in the report or its pictures or isn't needed, or if it doesn't say what was tried or why there is no finding.
- `STANDS`: you tried, and couldn't prove it wrong.

A doubt, or a small mistake that changes nothing, doesn't disprove an answer.

Write it to a file called `verdict.json` in the task folder:

- `verdict`: `STANDS` or `DISPROVED`.
- `reason`: why, in a few plain sentences, with the files and lines that show it.
- `security`: `true` if the report is about a security problem, otherwise `false`. The `security` field in `prompts/finding.schema.json` says what counts as one.
- `severity`, only for a finding: how bad the user's problem is. `critical`: money or a secret can be lost. `high`: many users can't use a main feature. `medium`: a feature fails for some users, or there is a way around it. `low`: anything smaller.
- `explains_report`, only for a finding: `true` if its cause explains what the user saw. If it is `false`, the verdict is `DISPROVED`.

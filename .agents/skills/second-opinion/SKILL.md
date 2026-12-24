---
name: second-opinion
description: Take an open pull request through up to three rounds of review by one model from another company, either Gemini 4 Neon in agy (the default) or GPT-6.3 Astra in codex, where Claude settles each finding with it before it fixes anything. Fixes the critical and major findings, and notes the rest in ISSUE.md. Use right after a pull request opens, for "/second-opinion 15", or "get a second opinion on this pull request".
---

# Second opinion

Work in a checkout of the pull request's branch, with no uncommitted changes. If another session is at work on that branch, stop and say so. Run this only on a pull request whose branch is in this repository and whose author the operator trusts, because the reviewer loads the settings it finds in the checkout. If a fix changes what the pull request does, update its title and description, as [`AGENTS.md`](../../../AGENTS.md) says.

```sh
.agents/skills/second-opinion/review.sh <command> <PR>
```

| Command | What it does |
|---|---|
| `round` | Starts a round: `round <PR>`, or `round <PR> codex` for the other reviewer. The reviewer reads the whole diff. The report is in `var/second-opinion/<PR>/round-<n>/` |
| `settle` | Records a verdict, or changes it: `settle <PR> <id> <severity> fix\|fixed\|noted\|dismissed\|asked "<why>"` |
| `discuss` | Sends the round's verdicts to the reviewer, once every finding has one, and prints each one it does not agree with |
| `settled` | Prints every verdict |

Run `round` and `discuss` in the background. Do not change the checkout while `round` or `discuss` runs, because the reviewer reads it.

## The reviewer

One model reviews, never two at once. Use the default unless the user names the other, as in "/second-opinion 15 codex", and then name it in every `round`:

| Reviewer | Model | Read-only |
|---|---|---|
| `agy`, the default (`default_reviewer=` in [`review.sh`](review.sh)) | Gemini 4 Neon at high | Settings for the one run deny writing files and running commands |
| `codex` | GPT-6.3 Astra at high | Codex's read-only sandbox |

The script also stops if the checkout changed while the reviewer ran.

It needs `gh`, and `agy` or `codex`, installed and signed in. If the reviewer cannot run, say so to the user and stop.

## 1. Up to three rounds

1. Run `round`, and read the report.
2. Give each finding a verdict, as [Verdicts](#verdicts) says. Its id is the reviewer, the round, and its place in the report, such as `agy-1-2`.
3. Run `discuss`. Where the reviewer disagrees, check what it says against the code. Change the verdict if it is right. If it is not, put your answer to it in the reason. Then run `discuss` again, until it prints `aligned`.
4. Fix every `fix`, push once, and settle each one as `fixed` with the commit. That ends the round.
5. If the round fixed anything, start the next one. After a round with nothing to fix, or after the third, finish.

Change a verdict for evidence, not to end the discussion. After three exchanges, settle what is still open as `asked`, with each view in the reason, and go on.

`DROPPED` means the reviewer failed twice. End the rounds, finish, and name the failure in the pull request comment and in the report. Never replace the reviewer with another model. On exit 4, pull, and start a new round. It drops the last round's verdicts that were neither fixed nor agreed, so those findings can come back.

## 2. Finish

1. Add the `noted` findings to `ISSUE.md` at the root of the repository, in one commit: one line each under `## Review notes`, with the file and line, the defect, and the pull request. Create the file or the section if it is missing. Push it. It needs no new review.
2. Comment on the pull request with every verdict and its reason. If the reviewer failed or did not answer, start the comment with the round and the reason it printed.
3. Report what was fixed, what was noted, what waits for the user, and where the reviewer did not agree.

Name a model in the comment only to say what it found or why it did not answer. Never credit one, there or in a commit, as [`AGENTS.md`](../../../AGENTS.md) says.

Do not merge.

## Verdicts

A finding is a claim, and so is its severity. Read the code, and reproduce a critical or major one before you act on it. Judge the severity by the scale in [`review.md`](review.md), whatever the reviewer called it.

| What you find | Verdict |
|---|---|
| Real, and critical or major. Fix it in this pull request | `fix`, then `fixed` once it is pushed |
| Real, and critical or major, and the fix needs a choice that `PLAN.md` and `ROADMAP.md` do not settle, or a change larger than this pull request. Put it to the user when the loop ends, with the options | `asked` |
| Real, and minor or less. Leave the code, unless the next commit rewrites those lines for another reason. Then it is a `fix`, because a note would be wrong at once | `noted` |
| Not real, or the same cause as another finding | `dismissed` |

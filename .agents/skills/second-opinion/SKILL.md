---
name: second-opinion
description: Take an open pull request through up to three rounds of review by one model from another company (Gemini 4 Neon by default, or GPT-6.3 Astra), where Claude settles each finding with it before it fixes anything, and then through CodeRabbit. Fixes the critical and major findings, and notes the rest in ISSUE.md. Use right after a pull request opens, for "/second-opinion 15", "get a second opinion on this pull request", or "address the CodeRabbit comments".
---

# Second opinion

Work in a checkout of the pull request's branch, with no uncommitted changes. If another session is at work on that branch, stop and say so. Run this only on a pull request whose branch is in this repository and whose author the operator trusts, because the reviewer's CLI loads the settings it finds in the checkout. If a fix changes what the pull request does, update its title and description, as [`AGENTS.md`](../../../AGENTS.md) says.

```sh
.agents/skills/second-opinion/review.sh <command> <PR>
```

| Command | What it does |
|---|---|
| `round` | Starts a round. The reviewer reads the whole diff, read-only. The report is in `var/second-opinion/<PR>/round-<n>/` |
| `settle` | Records a verdict, or changes it: `settle <PR> <id> <severity> fix\|fixed\|noted\|dismissed\|asked "<why>"` |
| `discuss` | Sends the round's verdicts to the reviewer, once every finding has one, and prints each one it does not agree with |
| `coderabbit` | Waits for CodeRabbit's review of the last commit, and asks for it, once, if CodeRabbit skipped the commit |
| `findings` | Prints CodeRabbit's findings that have no final verdict, worst first |
| `settled` | Prints every verdict |

Run `round`, `discuss`, and `coderabbit` in the background. Do not change the checkout while `round` or `discuss` runs, because the reviewer reads it.

## The reviewer

One model reviews, never two at once. The `reviewer=` line in [`review.sh`](review.sh) names it, and only the user changes it:

| `reviewer=` | Model | CLI |
|---|---|---|
| `gemini`, the default | Gemini 4 Neon at high | Antigravity, `agy` |
| `codex` | GPT-6.3 Astra at high | Codex, `codex` |

It needs `gh`, `jq`, Bun, the reviewer's CLI, signed in, and [Open Pstack](https://github.com/ericlitman/open-pstack), whose runner starts that CLI. Cursor's own pstack has no runner. Where one is missing, run the step that works and say in the pull request which did not run.

## 1. The reviewer, up to three rounds

1. Run `round`, and read the report.
2. Give each finding a verdict, as [Verdicts](#verdicts) says. Its id is the reviewer, the round, and its place in the report, such as `gemini-1-2`.
3. Run `discuss`. Where the reviewer disagrees, check what it says against the code. Change the verdict if it is right. If it is not, put your answer to it in the reason. Then run `discuss` again, until it prints `aligned`.
4. Fix every `fix`, push once, and settle each one as `fixed` with the commit. That ends the round.
5. If the round fixed anything, start the next one. After a round with nothing to fix, or after the third, go on to CodeRabbit.

Change a verdict for evidence, not to end the discussion. After three exchanges, settle what is still open as `asked`, with each view in the reason, and go on.

`DROPPED` means the reviewer failed twice. End the rounds, go on to CodeRabbit, and name the failure in the pull request comment and in the report. Never replace the reviewer with another model. On exit 7, pull, and start the round again.

## 2. CodeRabbit, once

CodeRabbit is not set up on this repository yet. Until it is, skip this step, and say so in the comment.

CodeRabbit allows a limited number of reviews, so ask for one only here, after the rounds end.

1. Run `coderabbit`. On exit 4 or 5 it may have no reviews left: report what it printed, and do not ask again.
2. Run `findings`, and give each one a verdict.
3. If one needs a fix, fix them all, push once, and start again from item 1, at most twice. Otherwise finish.

## 3. Finish

1. Add the `noted` findings to `ISSUE.md` at the root of the repository, in one commit: one line each under `## Review notes`, with the file and line, the defect, and the pull request. Create the file or the section if it is missing. Push it. It needs no new review.
2. Reply on each CodeRabbit thread, id `t...`, with its verdict and the commit, and resolve it.
3. Comment on the pull request with every verdict and its reason. Start the comment with each reviewer that failed or did not answer, CodeRabbit included: which step or round, and the reason it printed. If none did, say that all of them answered.
4. Report what was fixed, what was noted, what waits for the user, where the reviewer did not agree, and any reviewer that did not run.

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

`findings` exits 3 when CodeRabbit's format changed. Read the reviews on the pull request by hand, then fix [`findings.jq`](findings.jq).

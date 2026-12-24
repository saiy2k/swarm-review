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
| `round` | Starts a round: `round <PR>`, or `round <PR> codex` to name the reviewer. The reviewer reads the whole diff. Prints the id and heading of each finding. The report is in `var/second-opinion/<PR>/round-<n>/` |
| `settle` | Records a verdict, or changes it: `settle <PR> <id> <severity> fix\|fixed\|noted\|dismissed\|asked "<why>" [private\|public]`. See [Private findings](#private-findings) |
| `discuss` | Sends the reviewer every verdict it has not agreed to, from any round, and prints each one it does not agree with |
| `finish` | Prints what goes in the comment, what goes in `ISSUE.md`, and what only the user may see. Fails while a finding has no verdict or a `fix` is open |
| `settled` | Prints every verdict. None is ever deleted |

Run `round` and `discuss` in the background. Do not change the checkout while `round` or `discuss` runs, because the reviewer reads it.

## The reviewer

One model reviews, never two at once. Use the default unless the user names the other, as in "/second-opinion 15 codex". A `round` without a name keeps the reviewer of the last one:

| Reviewer | Model | Read-only |
|---|---|---|
| `agy`, the default (`default_reviewer=` in [`review.sh`](review.sh)) | Gemini 4 Neon at high | Settings for the one run deny writing files and running commands |
| `codex` | GPT-6.3 Astra at high | Codex's read-only sandbox |

The script also stops if the checkout or the verdicts changed while the reviewer ran. If it does, tell the user, and do not go on.

It needs `gh`, and `agy` or `codex`, installed and signed in. If the reviewer cannot run, say so to the user and stop.

## 1. Up to three rounds

1. Run `round`, and read the report.
2. Give each finding a verdict, as [Verdicts](#verdicts) says. Its id is the reviewer, the round, and its place in the report, such as `agy-1-2`. If `round` says that a finding has no heading, look for it in the report, and tell the user what it says.
3. Run `discuss`. Where the reviewer disagrees, check what it says against the code. Change the verdict if it is right. If it is not, put your answer to it in the reason. Then run `discuss` again, until it prints `aligned`.
4. Fix every `fix`, push once, and settle each one as `fixed` with the commit. That ends the round.
5. If the round fixed anything, start the next one. After a round with nothing to fix, or after the third, finish.

Change a verdict for evidence, not to end the discussion. After three exchanges, settle what is still open as `asked`, with each view in the reason, and go on.

`DROPPED` means the reviewer failed twice. End the rounds and finish. If it happens in `discuss`, still fix every `fix`: you reproduced it, and `finish` marks it as not discussed. Never replace the reviewer with another model unless the user names it.

On exit 4, pull, and start a new round. The verdicts stay, and the next `discuss` sends the ones that have no answer. If the new round reports the same defect again, dismiss the older one as the same cause.

## 2. Finish

1. Run `finish`. On exit 5, settle or fix what it prints, and run it again.
2. If it prints rows for `ISSUE.md`, add them to that file at the root of the repository, in one commit: one line each under `## Review notes`, with the file and line, the defect, and the pull request. Create the file or the section if it is missing. Push it. It needs no new review.
3. Comment on the pull request with the rows it prints for the comment, each with its verdict, its reason, and whether it was agreed, disputed, or not discussed. Add no ids or count, because a gap would show that something was left out. If the reviewer failed, start the comment with the round and the reason it printed.
4. Report what was fixed, what was noted, what waits for the user, where the reviewer did not agree, and every row that is for the user only.

Name a model in the comment only to say what it found or why it did not answer. Never credit one, there or in a commit, as [`AGENTS.md`](../../../AGENTS.md) says.

Do not merge.

## Private findings

This repository is public, and a leak cannot be undone. Settle a finding as `private` when it is about:

- a secret or private data that got out;
- a bug that others could use now, in this project or in another one. [`ROADMAP.md`](../../../ROADMAP.md) says to keep a live bug found in a project's old code out of this repository.

A critical finding is private without the word. A private one stays private, whatever its verdict becomes. Only when the user says that it may be public, end the command with `public`.

Tell the user about it at once. Put nothing about it, not even that there is one, in a commit message, a pushed file, `ISSUE.md`, or the pull request's title, description, or comments. A pushed fix gives it away too, so settle it as `asked`, and let the user decide how to fix it.

## Verdicts

A finding is a claim, and so is its severity. Read the code, and reproduce a critical or major one before you act on it. Judge the severity by the scale in [`review.md`](review.md), whatever the reviewer called it.

| What you find | Verdict |
|---|---|
| Real, and critical or major. Fix it in this pull request | `fix`, then `fixed` once it is pushed |
| Real, and critical or major, and the fix needs a choice that `PLAN.md` and `ROADMAP.md` do not settle, or a change larger than this pull request. Put it to the user when the loop ends, with the options | `asked` |
| Real, and minor or less. Leave the code, unless the next commit rewrites those lines for another reason. Then it is a `fix`, because a note would be wrong at once | `noted` |
| Not real, no longer there, or the same cause as another finding | `dismissed` |

After a change to `review.sh`, run `sh .agents/skills/second-opinion/test.sh`. It needs none of the reviewers.

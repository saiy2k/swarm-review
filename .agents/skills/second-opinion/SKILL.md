---
name: second-opinion
description: Have two models review an open pull request, Fable and one from another company, which is either Gemini 4 Neon in agy (the default) or GPT-6.3 Astra in codex. Claude settles each finding with both, fixes the major ones, notes the minor ones in ISSUE.md, and leaves the critical ones, and any they can't agree on, to the user. Use right after opening a pull request, without being asked, and for "/second-opinion 15", "/second-opinion 15 codex", or "get a second opinion on this pull request".
---

# Second opinion

Work in a clean checkout of the pull request's branch. Only review a branch of this repository whose author the user trusts, because the reviewers load the settings they find there. It needs `gh`, and `agy` or `codex`, signed in.

```sh
.agents/skills/second-opinion/review.sh find <PR> [agy|codex]
.agents/skills/second-opinion/review.sh discuss <PR>
```

Each command asks the model from the other company. Once it has started, ask Fable the same: a subagent with `model: fable` that can't edit files, given `find.md` or `discuss.md` and the folder `var/second-opinion/<PR>`. Tell it not to open the answers of the same run. When both have ended, save Fable's answer as the next number, like `find-2.md`.

Run everything in the background, and change nothing until both end. If one fails, pull if the branch moved, and run it once more. If it fails again, tell the user, and never switch to another model yourself.

## Each round, up to three

1. Run `find`, and read both answers. Reproduce each critical or major finding: it is only a claim, and so is its severity.
2. Add a row for each finding to `var/second-opinion/<PR>/verdicts.md`. Never delete a row.

   `| 1.2 | major | fix | open | <the finding> | <why> |`

   That is finding 2 of `find-1.md`, its severity, the verdict, and whether both reviewers agreed. [`discuss.md`](discuss.md) says what the verdicts mean.
3. Run `discuss`, and change `open` to `agreed` where both agree. Where one disagrees and is right, change the verdict. Where it is wrong, answer it in the reason. Then run `discuss` again, because all three must agree on the same verdict. After three times, make the verdict `asked` and the state `disputed`.
4. Fix every `fix`, push once, and change it to `fixed` with the commit. If you fixed anything, start the next round.

## Finish

1. This must print nothing: `grep -E '\| (fix|open) \|' var/second-opinion/<PR>/verdicts.md var/second-opinion/<PR>/private.md`. If a reviewer failed, change `open` to `not discussed`.
2. Add the `noted` rows of `verdicts.md` to `ISSUE.md`, under `## Review notes`, and push. Leave the numbers out, here and in the comment, because a gap shows that something is private.
3. Ask the user before you comment on the pull request with `verdicts.md`. Report what was fixed, what waits for them, and everything in `private.md`. Do not merge.

## Private findings

This repository is public. A critical finding, a leaked secret, or a live bug in any project goes in `private.md`, not in `verdicts.md`, and its verdict is `asked` if it is real, never `fix`. Tell the user at once, and let them decide. Put nothing about it, not even that there is one, in a commit, `ISSUE.md`, or the pull request.

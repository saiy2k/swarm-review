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

Each command asks the model from the other company, and Fable answers the same at the same time. Start the command in the background. It writes the files both read, then creates its own empty answer file, like `find-1.md`. As soon as that new file is there, start Fable in the background too: the `fable-reviewer` subagent, which can only read and search, given the absolute path of this checkout to work in, `find.md` or `discuss.md`, and the folder `var/second-opinion/<PR>`. Tell it not to open any `find-*.md` when it looks for defects, or the new file when it answers verdicts.

Change nothing until both end, any second try included, and only then save Fable's answer as the next number, like `find-2.md`, so that the other model can't read it. Save it only if it ends with `DONE` and the checkout is still clean and at the pull request's last commit. If not, Fable failed. It also failed if this session has no `fable-reviewer`: don't use another subagent. If one fails, wait for the other to end, then run it once more, or if the branch moved, pull and run both again. If one fails twice, tell the user, and never switch to another model yourself.

## Each round, up to three

1. Run `find`, and read both answers. Reproduce each critical or major finding: it is only a claim, and so is its severity.
2. Add a row for each finding to `var/second-opinion/<PR>/verdicts.md`. Never delete a row.

   `| 1.2 | major | fix | open | <the finding> | <why> |`

   That is finding 2 of `find-1.md`, its severity, the verdict, and whether both reviewers agreed. [`discuss.md`](discuss.md) says what the verdicts mean.
3. Run `discuss`, and change `open` to `agreed` where both agree. Where one disagrees and is right, change the verdict. Where it is wrong, answer it in the reason. While a row is `open`, run `discuss` again, because all three must agree on the same verdict. If it is still `open` after three times, make the verdict `asked` and the state `disputed`.
4. Fix every `fix` that is `agreed`, push once, and change it to `fixed` with the commit. If you fixed anything, start the next round.

## Finish

1. This must print nothing: `grep -E '\| (fix|open) \|' var/second-opinion/<PR>/verdicts.md var/second-opinion/<PR>/private.md`. If a reviewer failed, make the verdict of every `open` row `asked`, and its state `not discussed`.
2. Add the `noted` rows of `verdicts.md` to `ISSUE.md`, under `## Review notes`, and push. Leave the numbers out, here and in the comment, because a gap shows that something is private.
3. Ask the user before you comment on the pull request with `verdicts.md`. Report what was fixed, what waits for them, and everything in `private.md`. Do not merge.

## Private findings

This repository is public. A critical finding, a leaked secret, or a live bug in any project goes in `private.md`, not in `verdicts.md`, and its verdict is `asked` if it is real, never `fix`. Every other report of the same defect goes there too, with the same verdict, whatever its severity. Tell the user at once, and let them decide. Put nothing about it, not even that there is one, in a commit, `ISSUE.md`, or the pull request.

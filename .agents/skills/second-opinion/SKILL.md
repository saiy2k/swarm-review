---
name: second-opinion
description: Have Gemini 4 Neon, Fable and GPT-6.3 Astra, or the models the user names, review an open pull request. Claude settles each finding with the model that found it, fixes the major ones, notes the minor ones in docs/ISSUE.md, and leaves the critical ones, and any they can't agree on, to the user. Use right after opening a pull request, without being asked, and for "/second-opinion 15", "/second-opinion 15 gemini gpt", "/second-opinion 15 with 2 models", or "get a second opinion on this pull request".
---

# Second opinion

Work in a clean checkout of the pull request's branch. Only review a branch of this repository whose author the user trusts, because the reviewers load the settings they find there. It needs `gh`, `agy` for `gemini`, and `codex` for `gpt`, signed in.

```sh
.agents/skills/second-opinion/review.sh find <PR> [reviewer...]
.agents/skills/second-opinion/review.sh discuss <PR>
.agents/skills/second-opinion/review.sh check <PR>
```

[`review.sh`](review.sh) lists the reviewers. Name them only if the user asks for other ones than the default. If they only say how many, name that many from the top of the list. It saves the answers in `var/second-opinion/<PR>/answers`.

Start each command in the background, and change nothing until it ends. When it says to start `fable-reviewer`, do so in the background, give it the rows it prints and nothing about the other reviewers, and send its whole answer, unchanged, with the command it prints, never from a file, because the others could read one. Then check whether it asks once more, which means that it refused the answer. If Fable gives no answer, or this session has no `fable-reviewer`, send an empty one each time, and don't use another subagent. If the pull request changed during the run, pull and run it again. If a reviewer failed twice, tell the user, and never switch to another model yourself.

## Each round

`find` ends by saying how many rounds this pull request gets at most.

1. Run `find`, and read every answer. Reproduce each critical or major finding: it is only a claim, and so is its severity.
2. Add a row for each finding to `var/second-opinion/<PR>/answers/verdicts.md`. Never delete a row.

   `| 1-gemini.2 | major | fix | open | <the finding> | <why> |`

   That is finding 2 of `find-1-gemini.md`, its severity, the verdict, and whether its reviewer agreed. [`discuss.md`](discuss.md) says what the verdicts mean. If two reviewers found the same defect, give both rows the same verdict, and don't mention the other one in the reason.
3. Run `discuss`, which asks each reviewer only about its own findings, and change `open` to `agreed` where it agrees. Where it disagrees and is right, change the verdict. Where it is wrong, answer it in the reason. While a row is `open`, run `discuss` again, because you must both agree on the same verdict. If it is still `open` after three times, make the verdict `asked` and the state `disputed`: the user decides. If they say to fix it, fix it, push, change it to `fixed` with the commit, and start the next round, even if none is left.
4. Fix every `fix` that is `agreed`, push once, and change it to `fixed` with the commit. If you fixed anything and a round is left, start the next one.

## Finish

1. This must print nothing: `grep -E '\| (fix|open) \|' var/second-opinion/<PR>/answers/verdicts.md var/second-opinion/<PR>/private.md`. If a reviewer failed, make the verdict of every `open` row `asked`, and its state `not discussed`.
2. Add the `noted` rows of `verdicts.md` to `docs/ISSUE.md`, under `## Review notes`, and push. Leave the numbers out, here and in the comment, because a gap shows that something is private.
3. Run `check`. If the last commit was not reviewed, tell the user, and say what changed since the reviewed one.
4. Ask the user before you comment on the pull request with `verdicts.md`. Report what was fixed, what waits for them, and everything in `private.md`. Do not merge.

## Private findings

This repository is public. A critical finding, a leaked secret, or a live bug in any project goes in `var/second-opinion/<PR>/private.md`, not in `verdicts.md`, and its verdict is `asked` if it is real, never `fix`. Every other report of the same defect goes there too, with the same verdict, whatever its severity. Tell the user at once, and let them decide. Put nothing about it, not even that there is one, in a commit, `docs/ISSUE.md`, or the pull request.

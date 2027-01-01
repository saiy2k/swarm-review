# Instructions for agents

## Commits and pull requests

Credit only people. Leave AI assistants (Claude, Cursor, Codex, Copilot and any other) out of commit messages and pull requests, with no `Co-Authored-By` line and no "Generated with" line.

Many tools add these lines by default. Read the final commit message before you push, and remove any that slipped in.

## Other projects' issues

When you refer to another project's issue or pull request, don't link to it. GitHub can show our link on their page, which looks like spam from us. Write the project's name and the number in plain text, like "BlueWallet 9042". `owner/repo#9042` becomes a link too, so don't write that either.

## Merging

Pull requests are squash merged, and the pull request title becomes the whole commit message on `main`. Write the title as that message: one short line that starts with a verb and says what changes, like `Add roadmap and AGENTS.md`. Update it if the pull request changes.

Put the details and reasons in the pull request description. GitHub adds the pull request number to the commit, so readers can find them.

## Review

If you are Claude, run the [second-opinion](.agents/skills/second-opinion/SKILL.md) skill on each pull request right after you open it. Don't wait to be asked.

## Tests

Read [TESTING.md](TESTING.md) before you write or change a test.

## Keep it small

Write the least that does the job. Leave out any file, option or check that the change works without.

If a fix needs another layer of bookkeeping, make the design simpler instead. If a change grows well past what was asked, stop and say so before you go on.

Once something in `docs/SPEC.md` or `docs/TECH-DESIGN.md` is built, as code or as a page like `JOIN.md`, remove it there. Keep the reasons, and what isn't built yet. The exception is "How each step can end" in `docs/SPEC.md`: its flow chart and the states below it stay until all the code is finished, and say what the code does.

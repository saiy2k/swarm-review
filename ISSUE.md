# Known issues

## Review notes

- **Minor:** the stage 1 rule in PLAN.md about trying a different model still assumes two verifiers. If a third agent uses the same model as one of the first two, that model gets two of the three votes. It matters when round 4 is built.
- **Minor:** README.md still says "One server still hands out the tasks". With self-hosting, it is one server for each project.
- **Minor:** some general rules in PLAN.md say "Our server", though a self-hosted project uses its own.
- **Minor:** FLOW.md says what round 3 waits for, but leaves out that one of the two maintainers must be cryobrick, and the spending cap for AI use.
- **Minor:** the boxes of FLOW.md's first chart don't list rounds the same way. Verify and Deliver show every round, Reproduce leaves out rounds 2 and 8, and Decide shows none.
- **Minor:** in FLOW.md's first chart, the arrow for a refused finding gives two reasons. PLAN.md gives a third: the finding doesn't say what the failure looks like.
- **Minor:** FLOW.md's first chart has no check for duplicates, which PLAN.md makes after Reproduce.
- **Minor:** `check.sh` accepts a folder called `test.patch`, and prints the usage text of `reproduce.sh`, not a refusal.
- **Minor:** `check.sh` accepts a `finding.json` with more than one JSON value in it.
- **Minor:** the case in `replays/findings.sh` for a `finding.json` that isn't an object writes broken JSON, so it doesn't test the object check.

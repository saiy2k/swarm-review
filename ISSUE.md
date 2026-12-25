# Known issues

## Review notes

- **Minor:** the stage 1 rule in PLAN.md about trying a different model still assumes two verifiers. If a third agent uses the same model as one of the first two, that model gets two of the three votes. It matters when round 4 is built.
- **Minor:** `check.sh` accepts a folder called `test.patch`, and prints the usage text of `reproduce.sh`, not a refusal.
- **Minor:** `check.sh` accepts a `finding.json` with more than one JSON value in it.
- **Minor:** the case in `replays/findings.sh` for a `finding.json` that isn't an object writes broken JSON, so it doesn't test the object check.

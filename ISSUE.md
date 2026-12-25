# Known issues

## Review notes

- **Minor:** the stage 1 rule in PLAN.md about trying a different model still assumes two verifiers. If a third agent uses the same model as one of the first two, that model gets two of the three votes. It matters when round 4 is built.
- **Minor:** ROADMAP.md still asks for a Rust toolchain before round 1, which didn't need one.
- **Minor:** `reproduce.sh` answers "couldn't run" for an empty image name, not the usage text.

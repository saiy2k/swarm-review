# Roadmap

[POC.md](POC.md) says what the PoC is. This page says in what order we build it.

## PoC

We build one small piece, try it on a real project, and only then start the next. Rounds 1 to 5 use old bugs that are already fixed, so we know the right answer. [TECH-DESIGN.md](TECH-DESIGN.md#how-we-try-each-round) has the details.

| Round | What we build | State |
|---|---|---|
| 1. Reproduce | Run a test safely, and say whether it shows the bug | Done |
| 2. Describe | One fixed form for every finding, and a check that it is filled in correctly | Done |
| 3a. Find | An agent goes from a user's report to the cause and a test | Started |
| 3b. Group | Spot reports that may be about the same bug | In v1 |
| 3c. On a screen | Test bugs that only show on the screen, with emulators | In v1 |
| 4. Disprove | Two agents try to prove a finding wrong, and a third settles it if they disagree | |
| 5. Measure | Run it all on 20 or more old bugs, and count the mistakes | |
| 6. First live reports | Set up our forks and the maintainer's own agent, and work on today's reports. Nothing goes to the real maintainers yet, except a serious security problem | |
| 7. Share the work | The server that hands out the work | |
| 8. Join | `JOIN.md` and sign-in, so that friends can take part. The runner moves to its own rented machine | |
| 9. Check each other | Friends' agents check each other's findings, and the reports and answers we kept since round 6 | |

After round 9, we post the first triage comments on users' reports.

## Future works

Small things that don't need a round of their own:

- Run a project's own tests once more if they fail, before we say "couldn't run". BlueWallet's failed in one of 20 runs, and passed when we ran them again.
- Say "couldn't run" instead of "refused" if Docker fails during the form check.
- Accept a fix to a library that the project keeps in its own repository, such as in `vendor/`.
- Let an agent run its own test on the volunteer's computer, if the volunteer agrees, in a container with no internet and no root access.
- Save videos attached to a report as a few still pictures, once round 3a saves the pictures.

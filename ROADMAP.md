# Roadmap

[POC.md](POC.md) says what the PoC is. This page says in what order we build it.

## PoC

We build one small piece, try it on a real project, and only then start the next. Rounds 1 to 5 use old bugs that are already fixed, so we know the right answer. [TECH-DESIGN.md](TECH-DESIGN.md#how-we-try-each-round) has the details.

| Round | What we build | State |
|---|---|---|
| 1. Reproduce | Run a test safely, and say whether it shows the bug | Done |
| 2. Describe | One fixed form for every finding, and a check that it is filled in correctly | Done |
| 3a. Find | An agent goes from a user's report to the cause and a test | Started |
| 3b. Group | Spot reports that may be about the same bug | |
| 3c. On a screen | Test bugs that only show on the screen, with emulators | In v1 |
| 4. Disprove | Two agents try to prove a finding wrong, and a third settles it if they disagree | |
| 5. Measure | Run it all on 20 or more old bugs, and count the mistakes | |
| 6. First live reports | Set up our forks and the maintainer's own agent, and work on today's reports. Nothing goes to the real maintainers yet, except a serious security problem | |
| 7. Share the work | The server that hands out the work | |
| 8. Join | `JOIN.md` and sign-in, so that friends can take part. The runner moves to its own rented machine | |
| 9. Check each other | Friends' agents check each other's findings, and the reports and answers we kept since round 6 | |

After round 9, we post the first triage comments on users' reports.

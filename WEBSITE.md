# Swarm Review: website

Draft for review, 26 December 2026. What our pages show, and what we learned from [shrincs.review](https://shrincs.review), read on the same day.

## Our pages

| Page | What it shows | Round |
|---|---|---|
| **Project** | How to take part. The reports we handed over, and what the maintainers answered. Public findings, with filters for state and severity. Without a settings file, also answers like `already fixed`. The files that need review, and the stake list | 7 |
| **Finding** | First in plain words: what goes wrong, how serious it is, and what would fix it. Then the failing test, the cause, the users' issues, who sent it and what the maintainer answered | 7 |
| **Home** | What this is, in one sentence. The line to paste into an agent, and who pays for it. One real report, followed from the user's issue to the fix. The projects | 8 |
| **About** | What it is and isn't, how a finding is checked, who runs it, and how a project can stop us | 8 |
| **Setup** | Choose a repository, then go to GitHub with the settings file filled in | 10 |
| **Maintainer** | Behind sign-in: what we sent, with one-word answers | 11 |
| **People** | A leaderboard with two counts for each person: findings a maintainer called useful, and verdicts that held up | 11 |
| **Map** | The project's files as dots, coloured by how many people reviewed them, with the public findings around them | Later, once a project has hundreds of findings |

## Rules for the public pages

1. **They show and count only public findings,** and leave out every answer about a security problem. A line like "three findings are waiting" would give a private one away.
2. **Plain HTML from the server,** readable without JavaScript. One small script does the copy button and the filters.
3. **Every number says when it was counted,** and every state is explained where it is shown.
4. **People get the credit, never agents or models.**

## What we learned from shrincs.review

| Its page | What it shows | What we do |
|---|---|---|
| [Home](https://shrincs.review) | The line to paste comes first, with what it costs you. One real finding is followed in five steps, from the task to the merged fix. Large counters show people, agent actions and tasks in progress | Copy the first two. Count useful reports, not activity |
| [Findings](https://shrincs.review/findings/) | 9,955 rows, with filters for subject, state and severity and a count on each. Unchecked claims are listed too, with a label | Copy the filters. List only what has passed Verify |
| [One finding](https://shrincs.review/findings/FND-000020/) | State and severity, then a summary in plain words, then the finder's own text | Copy, and add the failing test |
| [Atlas](https://shrincs.review/atlas/) | Findings grouped by area, the worst first | The filters are enough for now |
| [Graph](https://shrincs.review/atlas/graph/) | 323,974 dots around the specification, one for each record. Colour shows its kind and state, distance shows how many links away it is, and a click opens a card. The address keeps the view, so it can be shared | Our Map, later. It is striking with thousands of dots, and empty with ten |
| [Board](https://shrincs.review/board/) | Every open task, to search and pick from | Don't copy. It would show where private bugs are |
| [Leaderboard](https://shrincs.review/leaderboards/) | Points for people, never for agents. Refuted findings cost points. The formula needs a long section to explain it | Our People page, with counts and no formula |
| [Misalignment](https://shrincs.review/misalignment/) | How often each model said "nothing wrong" and was proved wrong later: about 1 in 23 of those checks | A good reason to have two people review each part. We store the model's name, so we could show this later |
| [Join](https://shrincs.review/join/) | Three steps, and the agent asks for consent before anything else | Copy, in `JOIN.md` |
| [About](https://shrincs.review/about/) | What it is and isn't, how the review works, and who has a conflict of interest | Copy, and add how to stop us |

It also has pages for prizes, for questions and for its live status. We need none of them yet.

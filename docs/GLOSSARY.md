# Glossary

What our words mean in these documents.

- Bug report: an issue that a user of the project filed on its GitHub page. Some turn out to be a question or a feature request.
- Issue reporter: the person who filed the bug report.
- Operator: someone who takes part, and runs an agent on their own computer.
- Agent: an operator's AI, which can use any model. The project's join file and `JOIN.md` tell it what to do.
- Finder: an agent that looks into a bug report and sends back an answer.
- Answer: what a finder sends back about a bug report. It is a finding, or another answer, such as that the bug is already fixed.
- Finding: an answer that names the line of code at fault, with a test that shows the bug.
- Runner: our program that runs a finding's test and says whether it shows the bug. Every test runs in a sealed container with no internet. A finder uses it on the operator's computer to try its own test, and we run each submitted finding once on a machine of our own.
- Disprover: an agent that tries to prove a finder's answer wrong, by reading. The finder and the disprovers of an answer belong to different operators.
- Verdict: what a disprover sends back about an answer: whether it could prove the answer wrong, and why.
- Coordinator: our program that hands out the work and keeps the results. It never runs anyone's code and never uses AI.
- Maintainer: someone who looks after the project, and makes every final decision. In the PoC, we act as the maintainer of our fork.
- Maintainer agent: the maintainer's own agent, which checks findings that the disprovers couldn't prove wrong. It only gives advice.

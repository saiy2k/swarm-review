-- The design of the coordinator's database in milestone 3. No code uses it yet. API.md has the calls.
-- Times are Unix seconds. 0 is no and 1 is yes.
-- SQLite checks what REFERENCES says only on a connection that ran PRAGMA foreign_keys = ON, so each one runs it first.
-- There is no queue: what is left to do is a question to these tables.

CREATE TABLE projects (
    name        TEXT PRIMARY KEY,   -- as in its join link, like bluewallet
    issues      TEXT NOT NULL,      -- OWNER/NAME of the repository where users file reports
    code        TEXT NOT NULL,      -- OWNER/NAME of the repository that agents and the runner read: our fork
    commit_hash TEXT,               -- the last commit that the runner could build. New tasks are about this one
    next_commit TEXT,               -- a newer one that the runner still has to build
    build_log   TEXT                -- why next_commit didn't build. The runner skips it until there is a newer one, or we clear this
) STRICT;

-- Everyone who can call the coordinator. In milestone 3 we add them by hand.
CREATE TABLE accounts (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL UNIQUE,
    role       TEXT NOT NULL CHECK (role IN ('operator', 'runner', 'maintainer_agent', 'maintainer')),
    token_hash TEXT NOT NULL UNIQUE,    -- SHA-256, so that a copy of this file lets nobody in
    seen_at    INTEGER                  -- the last call. Disprovers are drawn from those of the last week
) STRICT;

-- A user's report. SPEC.md says when one is triaged again. It then gets a new row with the next round, so the three tries,
-- and who can get it, start again by themselves. If the last round needs a decision, the next one waits for it.
-- Once a finder got the report, its text and files stay as they are, so everyone in the round reads the same, and so do we.
-- What is posted after that is newer than updated_at, so it counts as new for the next round.
CREATE TABLE reports (
    id         INTEGER PRIMARY KEY,
    project    TEXT NOT NULL REFERENCES projects,
    number     INTEGER NOT NULL,            -- the issue's number on GitHub
    round      INTEGER NOT NULL DEFAULT 1,
    text       TEXT NOT NULL,               -- report.md, with the comments. fetch doesn't save those yet
    open       INTEGER NOT NULL CHECK (open IN (0, 1)),     -- on GitHub
    updated_at INTEGER NOT NULL,            -- when the newest post or edit in the text was made
    UNIQUE (project, number, round)
) STRICT;

-- A report's pictures and logs.
CREATE TABLE files (
    report_id INTEGER NOT NULL REFERENCES reports,
    name      TEXT NOT NULL,    -- ours, like picture-1.png or log-1.txt, so that it can't be the name of an answer's file
    content   BLOB NOT NULL,
    PRIMARY KEY (report_id, name)
) STRICT;

-- One piece of work for one account. A finder's task is also one try, with the tasks that check its answer.
CREATE TABLE tasks (
    id          INTEGER PRIMARY KEY,
    report_id   INTEGER NOT NULL REFERENCES reports,
    account_id  INTEGER NOT NULL REFERENCES accounts,
    kind        TEXT NOT NULL CHECK (kind IN ('triage', 'disprove', 'advise')),
    commit_hash TEXT,                       -- triage only. The other two use the finder's
    checks      INTEGER,                    -- the finder's task whose answer this one checks, on the same report
    given_at    INTEGER,                    -- empty while a disprover is drawn, but hasn't asked for work yet. They can't see it
    due_at      INTEGER NOT NULL,           -- a day after it was drawn, and once it was given, a day after that. Waiting for the runner moves it
    UNIQUE (id, kind),
    UNIQUE (id, report_id),
    FOREIGN KEY (checks, report_id) REFERENCES tasks (id, report_id),
    CHECK ((kind = 'triage') = (commit_hash IS NOT NULL)),
    CHECK ((kind = 'triage') = (checks IS NULL))
) STRICT;
CREATE INDEX tasks_of_report ON tasks (report_id);
CREATE INDEX tasks_of_account ON tasks (account_id);
-- Nobody checks the same answer twice. Someone who was drawn, but never asked for the task, can be drawn again.
CREATE UNIQUE INDEX one_verdict ON tasks (checks, account_id) WHERE kind = 'disprove' AND given_at IS NOT NULL;

-- A finding that a finder submitted, and its one run on our runner. When it passes, the coordinator adds the answer FOUND
-- in the same transaction, so the finding isn't lost if the agent stops.
CREATE TABLE runs (
    id         INTEGER PRIMARY KEY,
    task_id    INTEGER NOT NULL REFERENCES tasks,
    finding    TEXT NOT NULL,   -- finding.json
    test_patch TEXT NOT NULL,
    fix_patch  TEXT,
    model      TEXT NOT NULL,   -- goes into the answer
    asked_at   INTEGER NOT NULL,
    started_at INTEGER,         -- stays empty if the coordinator refused it at once. That doesn't count towards the five
    done_at    INTEGER,
    answer     TEXT,            -- the last line of swarm-review check
    log        TEXT,            -- all of it, with the last 1 MB of each test
    passed     INTEGER NOT NULL AS (answer IS NOT NULL
        AND answer IN ('FAILS_AS_CLAIMED', 'FAILS_AS_CLAIMED_AND_PASSES_WITH_FIX')),
    security   INTEGER NOT NULL AS (iif(json_valid(finding), finding ->> 'security' IS 1, 0)),  -- as in the finding
    UNIQUE (id, task_id, passed, security),
    CHECK ((done_at IS NULL) = (answer IS NULL))
) STRICT;
CREATE INDEX runs_of_task ON runs (task_id);
CREATE UNIQUE INDEX one_run_at_a_time ON runs (task_id) WHERE done_at IS NULL;

-- What came back for a task. A task without one is still open, ran out of time, or had five runs that failed.
CREATE TABLE answers (
    task_id      INTEGER PRIMARY KEY,
    kind         TEXT NOT NULL, -- the task's
    answer       TEXT NOT NULL,
    run_id       INTEGER,       -- the finding: a run of this task that passed
    run_passed   INTEGER NOT NULL AS (1),
    text         TEXT,          -- the reason, or what was tried. A finding has its own
    fixed_by     TEXT,          -- the commit or pull request
    explains     INTEGER CHECK (explains IN (0, 1)),    -- a disprover: does the finding explain the report?
    security     INTEGER NOT NULL CHECK (security IN (0, 1)),   -- for a finding, what the finding says
    severity     TEXT CHECK (severity IN ('low', 'medium', 'high', 'critical')),
    model        TEXT NOT NULL,
    submitted_at INTEGER NOT NULL,
    FOREIGN KEY (task_id, kind) REFERENCES tasks (id, kind),
    FOREIGN KEY (run_id, task_id, run_passed, security) REFERENCES runs (id, task_id, passed, security),
    CHECK (CASE kind
        WHEN 'triage' THEN answer IN ('FOUND', 'ALREADY_FIXED', 'WORKS_AS_INTENDED', 'NOT_REPRODUCED', 'NOT_A_BUG')
        WHEN 'disprove' THEN answer IN ('STANDS', 'DISPROVED')
        ELSE answer IN ('APPROVE', 'REJECT')
    END),
    CHECK ((answer = 'FOUND') = (run_id IS NOT NULL)),
    CHECK ((answer = 'FOUND') = (text IS NULL)),
    CHECK ((answer = 'ALREADY_FIXED') = (fixed_by IS NOT NULL)),
    CHECK ((security = 1 OR explains IS NOT NULL) = (severity IS NOT NULL))    -- a verdict on a finding always has one
) STRICT;

-- What we decided, as the maintainer. It is final: a report with a row here is given to nobody. Only a new round can follow.
CREATE TABLE decisions (
    report_id  INTEGER PRIMARY KEY REFERENCES reports,
    task_id    INTEGER,         -- the finder's task, on this report. Empty if no answer is left
    decision   TEXT NOT NULL CHECK (decision IN (
        'APPROVED',     -- we can post the answer, or what was tried if none is left
        'REJECTED')),   -- we post nothing
    reason     TEXT NOT NULL,
    decided_at INTEGER NOT NULL,
    FOREIGN KEY (task_id, report_id) REFERENCES tasks (id, report_id)
) STRICT;

-- Where each try is, whatever we decided. The rules on tries in docs/SPEC.md are here and nowhere else.
CREATE VIEW tries AS
SELECT task.id AS task_id, task.report_id,
    CASE
        WHEN answer.task_id IS NULL THEN CASE
            WHEN EXISTS (SELECT 1 FROM runs WHERE task_id = task.id AND done_at IS NULL) THEN 'FINDING'
            WHEN 5 <= (SELECT count(*) FROM runs WHERE task_id = task.id AND started_at IS NOT NULL) THEN 'FAILED'
            WHEN task.due_at > unixepoch() THEN 'FINDING'
            WHEN EXISTS (SELECT 1 FROM runs WHERE task_id = task.id) THEN 'FAILED'
            ELSE 'ABANDONED'    -- doesn't count as a try
        END
        WHEN 2 <= (SELECT count(*) FROM tasks JOIN answers ON task_id = id
            WHERE checks = task.id AND answers.answer = 'DISPROVED') THEN 'FAILED'
        WHEN 2 <= (SELECT count(*) FROM tasks JOIN answers ON task_id = id
            WHERE checks = task.id AND answers.answer = 'STANDS') THEN 'STANDS'
        ELSE 'CHECKING'
    END AS state
FROM tasks AS task LEFT JOIN answers AS answer ON answer.task_id = task.id
WHERE task.kind = 'triage';

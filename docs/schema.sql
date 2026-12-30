-- The design of the coordinator's database in milestone 3. No code uses it yet. API.md has the calls.
-- Times are Unix seconds. 0 is no and 1 is yes.
-- There is no queue: what is left to do is a question to these tables.

CREATE TABLE projects (
    name        TEXT PRIMARY KEY,   -- as in its join link, like bluewallet
    issues      TEXT NOT NULL,      -- OWNER/NAME of the repository where users file reports
    code        TEXT NOT NULL,      -- OWNER/NAME of the repository that agents and the runner read: our fork
    commit_hash TEXT,               -- the last commit that the runner could build. New tasks are about this one
    next_commit TEXT                -- a newer one that the runner still has to build
) STRICT;

-- Everyone who can call the coordinator. In milestone 3 we add them by hand.
CREATE TABLE accounts (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL UNIQUE,
    role       TEXT NOT NULL CHECK (role IN ('operator', 'runner', 'maintainer_agent', 'maintainer')),
    token_hash TEXT NOT NULL UNIQUE,    -- SHA-256, so that a copy of this file lets nobody in
    seen_at    INTEGER                  -- the last call. Disprovers are drawn from those of the last week
) STRICT;

-- A user's report. If somebody posts something new on it after it was settled, it gets a new row with the next round.
-- So the three tries, and who can get it, start again by themselves. Until then, new text replaces the old.
-- If we rejected an answer to it, there is no next round.
CREATE TABLE reports (
    id         INTEGER PRIMARY KEY,
    project    TEXT NOT NULL REFERENCES projects,
    number     INTEGER NOT NULL,            -- the issue's number on GitHub
    round      INTEGER NOT NULL DEFAULT 1,
    text       TEXT NOT NULL,               -- report.md, as fetch writes it
    open       INTEGER NOT NULL CHECK (open IN (0, 1)),     -- on GitHub
    updated_at INTEGER NOT NULL,            -- GitHub's time of the last change that we have
    UNIQUE (project, number, round)
) STRICT;

-- A report's pictures and logs.
CREATE TABLE files (
    report_id INTEGER NOT NULL REFERENCES reports,
    name      TEXT NOT NULL,    -- as in the report's text, like picture-1.png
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
    checks      INTEGER REFERENCES tasks,   -- the finder's task whose answer this one checks
    given_at    INTEGER,                    -- empty while a disprover is drawn, but hasn't asked for work yet
    due_at      INTEGER NOT NULL,           -- a day after it was given or drawn. Waiting for the runner moves it
    CHECK ((kind = 'triage') = (commit_hash IS NOT NULL)),
    CHECK ((kind = 'triage') = (checks IS NULL))
) STRICT;
CREATE INDEX tasks_of_report ON tasks (report_id);
CREATE INDEX tasks_of_account ON tasks (account_id);
-- Nobody checks the same answer twice.
CREATE UNIQUE INDEX one_verdict ON tasks (checks, account_id) WHERE kind = 'disprove';

-- A finding that a finder sent to the runner. The one it hands in is a run that passed.
CREATE TABLE runs (
    id         INTEGER PRIMARY KEY,
    task_id    INTEGER NOT NULL REFERENCES tasks,
    finding    TEXT NOT NULL,   -- finding.json
    test_patch TEXT NOT NULL,
    fix_patch  TEXT,
    asked_at   INTEGER NOT NULL,
    started_at INTEGER,
    done_at    INTEGER,
    answer     TEXT,            -- the last line of swarm-review check
    log        TEXT,            -- the last 1 MB
    passed     INTEGER NOT NULL AS (answer IS NOT NULL
        AND answer IN ('FAILS_AS_CLAIMED', 'FAILS_AS_CLAIMED, and passes with the fix')),
    CHECK ((done_at IS NULL) = (answer IS NULL))
) STRICT;
CREATE INDEX runs_of_task ON runs (task_id);
CREATE UNIQUE INDEX one_run_at_a_time ON runs (task_id) WHERE done_at IS NULL;

-- What came back for a task. A task without one is still open, or ran out of time.
CREATE TABLE answers (
    task_id      INTEGER PRIMARY KEY REFERENCES tasks,
    answer       TEXT NOT NULL CHECK (answer IN (
        'FOUND', 'ALREADY_FIXED', 'WORKS_AS_INTENDED', 'NOT_REPRODUCED', 'NOT_A_BUG',   -- triage
        'STANDS', 'DISPROVED',                                                          -- disprove
        'APPROVE', 'REJECT')),                                                          -- advise
    run_id       INTEGER REFERENCES runs,
    text         TEXT,          -- the reason, or what was tried. A finding has its own
    fixed_by     TEXT,          -- the commit or pull request
    explains     INTEGER CHECK (explains IN (0, 1)),    -- a disprover: does the finding explain the report?
    security     INTEGER NOT NULL CHECK (security IN (0, 1)),
    severity     TEXT CHECK (severity IN ('low', 'medium', 'high', 'critical')),
    model        TEXT NOT NULL,
    submitted_at INTEGER NOT NULL,
    CHECK ((answer = 'FOUND') = (run_id IS NOT NULL)),
    CHECK ((answer = 'FOUND') = (text IS NULL)),
    CHECK ((answer = 'ALREADY_FIXED') = (fixed_by IS NOT NULL)),
    CHECK (security = (severity IS NOT NULL))
) STRICT;

-- What we decided, as the maintainer. It is final: a report with a row here is given to nobody.
CREATE TABLE decisions (
    report_id  INTEGER PRIMARY KEY REFERENCES reports,
    task_id    INTEGER REFERENCES tasks,    -- the finder's task. Empty if no answer is left
    decision   TEXT NOT NULL CHECK (decision IN (
        'APPROVED',     -- we can post the answer, or what was tried if none is left
        'REJECTED')),   -- we post nothing
    reason     TEXT NOT NULL,
    decided_at INTEGER NOT NULL
) STRICT;

-- Where each try is, whatever we decided. The rules on tries in docs/SPEC.md are here and nowhere else.
CREATE VIEW tries AS
SELECT task.id AS task_id, task.report_id,
    CASE
        WHEN answer.task_id IS NULL THEN CASE
            WHEN task.due_at > unixepoch() THEN 'FINDING'
            WHEN EXISTS (SELECT 1 FROM runs WHERE task_id = task.id AND done_at IS NULL) THEN 'FINDING'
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

-- Projets-enveloppes : projets, dépenses prévues, fléchage des virements et des dépenses. Un
-- virement peut avoir un projet comme côté (`from_kind`/`to_kind` = 'project').

CREATE TABLE projects (
    id        TEXT PRIMARY KEY,
    name      TEXT NOT NULL,
    target    TEXT NOT NULL,
    deadline  TEXT,                 -- AAAA-MM
    initial   TEXT NOT NULL,        -- déjà réuni
    archived  INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE planned_expenses (
    id          TEXT PRIMARY KEY,
    project_id  TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    label       TEXT NOT NULL,
    amount      TEXT NOT NULL,
    remind_on   TEXT,               -- AAAA-MM-JJ
    done        INTEGER NOT NULL DEFAULT 0,
    position    INTEGER NOT NULL
);

ALTER TABLE transfers ADD COLUMN project_id TEXT;
ALTER TABLE expenses ADD COLUMN project_id TEXT;

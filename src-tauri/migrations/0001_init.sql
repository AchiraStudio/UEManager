CREATE TABLE scan_roots (
    id   INTEGER PRIMARY KEY,
    path TEXT NOT NULL UNIQUE COLLATE NOCASE
);

CREATE TABLE projects (
    id                 INTEGER PRIMARY KEY,
    path               TEXT NOT NULL UNIQUE COLLATE NOCASE,
    name               TEXT NOT NULL,
    engine_association TEXT NOT NULL,
    kind               TEXT NOT NULL,
    description        TEXT NOT NULL,
    category           TEXT NOT NULL,
    target_platforms   TEXT NOT NULL,
    enabled_plugins    INTEGER NOT NULL,
    parse_error        TEXT,
    modified_at        INTEGER,
    last_launched_at   INTEGER,
    discovered_at      INTEGER NOT NULL
);

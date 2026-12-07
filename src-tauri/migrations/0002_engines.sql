-- Engines found on disk or added by hand. What an engine looks like (version, problems) is read
-- from disk each time it is listed, so only identity and the cached size are stored.
CREATE TABLE engines (
    id               INTEGER PRIMARY KEY,
    path             TEXT NOT NULL UNIQUE COLLATE NOCASE,
    -- What a project's EngineAssociation says: "5.9" for launcher installs, a GUID for source builds.
    association_key  TEXT,
    custom           INTEGER NOT NULL DEFAULT 0,
    size_bytes       INTEGER,
    size_measured_at INTEGER,
    discovered_at    INTEGER NOT NULL
);

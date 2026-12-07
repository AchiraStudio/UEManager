-- A project's size takes a while to count, so it is measured on request and kept.
ALTER TABLE projects ADD COLUMN size_bytes INTEGER;
ALTER TABLE projects ADD COLUMN size_measured_at INTEGER;

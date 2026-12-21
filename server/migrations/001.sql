CREATE TABLE revisions (
    owner TEXT NOT NULL,
    project TEXT NOT NULL,
    revision INTEGER NOT NULL CHECK(revision > 0),
    fingerprint TEXT NOT NULL,
    document TEXT NOT NULL,
    PRIMARY KEY (owner, project, revision)
) STRICT;
PRAGMA user_version = 1;

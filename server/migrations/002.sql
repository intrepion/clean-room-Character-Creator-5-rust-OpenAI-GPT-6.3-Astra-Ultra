CREATE TABLE receipts (
    owner TEXT NOT NULL,
    request TEXT NOT NULL,
    project TEXT NOT NULL,
    revision INTEGER NOT NULL,
    PRIMARY KEY (owner, request),
    FOREIGN KEY (owner, project, revision)
        REFERENCES revisions (owner, project, revision)
) STRICT;
PRAGMA user_version = 2;

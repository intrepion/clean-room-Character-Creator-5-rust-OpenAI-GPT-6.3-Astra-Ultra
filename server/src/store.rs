use crate::proto::sitterlight::sync::v1::*;
use connectrpc::ConnectError as Error;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use std::path::Path;

pub fn open(path: &Path) -> rusqlite::Result<Connection> {
    let mut db = Connection::open(path)?;
    db.pragma_update(None, "foreign_keys", true)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: u32 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version > 2 {
        return Err(rusqlite::Error::InvalidQuery);
    }
    if version < 1 {
        tx.execute_batch(include_str!("../migrations/001.sql"))?
    }
    if version < 2 {
        tx.execute_batch(include_str!("../migrations/002.sql"))?
    }
    tx.commit()?;
    Ok(db)
}

pub fn internal(_: impl std::fmt::Display) -> Error {
    Error::internal("Database operation failed")
}
fn missing() -> Error {
    Error::not_found("Project or revision unavailable")
}

pub fn publish(
    db: &mut Connection,
    owner: String,
    data: PublishRequest,
) -> Result<Revision, Error> {
    if !crate::auth::valid_key(&data.request_id) {
        return Err(Error::invalid_argument("Invalid request ID"));
    }
    let project = storage::decode(data.document.as_bytes())
        .map_err(|_| Error::invalid_argument("Invalid Sitterlight document"))?;
    let fingerprint = project.fingerprint();
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(internal)?;
    let id = data.project_id;
    // Compare the complete accepted document, not only its final character fingerprint.
    let previous: Option<(String, u32, String)> = tx
        .query_row(
            "SELECT r.project, r.revision, r.document FROM receipts AS q
         JOIN revisions AS r USING (owner,project,revision)
         WHERE q.owner=?1 AND q.request=?2",
            params![owner, data.request_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .map_err(internal)?;
    if let Some((other, revision, bytes)) = previous {
        if other != id || revision - 1 != data.expected_revision || data.document != bytes {
            return Err(Error::already_exists(
                "Request ID belongs to another publication",
            ));
        }
        return Ok(Revision {
            revision,
            fingerprint,
            ..Default::default()
        });
    }
    let latest: u32 = tx
        .query_row(
            "SELECT COALESCE(MAX(revision),0) FROM revisions WHERE owner=?1 AND project=?2",
            params![owner, id],
            |r| r.get(0),
        )
        .map_err(internal)?;
    if latest != data.expected_revision {
        return Err(Error::aborted(
            "Revision changed. Open the latest as a separate copy or publish under a new project ID.",
        ));
    }
    let revision = latest
        .checked_add(1)
        .ok_or_else(|| Error::resource_exhausted("Revision limit reached"))?;
    tx.execute(
        "INSERT INTO revisions VALUES(?1,?2,?3,?4,?5)",
        params![owner, id, revision, fingerprint, data.document],
    )
    .map_err(internal)?;
    tx.execute(
        "INSERT INTO receipts VALUES(?1,?2,?3,?4)",
        params![owner, data.request_id, id, revision],
    )
    .map_err(internal)?;
    tx.commit().map_err(internal)?;
    Ok(Revision {
        revision,
        fingerprint,
        ..Default::default()
    })
}
pub fn read(db: &mut Connection, owner: String, data: ReadRequest) -> Result<Snapshot, Error> {
    let snapshot = db
        .query_row(
            "SELECT revision,fingerprint,document FROM revisions
         WHERE owner=?1 AND project=?2 AND (?3=0 OR revision=?3)
         ORDER BY revision DESC LIMIT 1",
            params![owner, data.project_id, data.revision],
            |r| {
                Ok(Snapshot {
                    revision: r.get(0)?,
                    fingerprint: r.get(1)?,
                    document: r.get(2)?,
                    ..Default::default()
                })
            },
        )
        .optional()
        .map_err(internal)?
        .ok_or_else(missing)?;
    if !storage::decode(snapshot.document.as_bytes())
        .is_ok_and(|p| p.fingerprint() == snapshot.fingerprint)
    {
        return Err(Error::data_loss("Revision validation failed"));
    }
    Ok(snapshot)
}
pub fn history(
    db: &mut Connection,
    owner: String,
    data: HistoryRequest,
) -> Result<HistoryPage, Error> {
    let mut query = db
        .prepare(
            "SELECT revision,fingerprint FROM revisions
         WHERE owner=?1 AND project=?2 AND (?3=0 OR revision<?3)
         ORDER BY revision DESC LIMIT 50",
        )
        .map_err(internal)?;
    let items = query
        .query_map(params![owner, data.project_id, data.before], |r| {
            Ok(Revision {
                revision: r.get(0)?,
                fingerprint: r.get(1)?,
                ..Default::default()
            })
        })
        .map_err(internal)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(internal)?;
    Ok(HistoryPage {
        items,
        ..Default::default()
    })
}

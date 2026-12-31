use fjall::{Database, KeyspaceCreateOptions, PersistMode};
use test_log::test;

/// While another opening holds the lock of a database it is still creating,
/// its version marker there and not yet written, an opening is told the
/// database is locked.
#[test]
fn db_open_during_creation_is_locked() -> fjall::Result<()> {
    let folder = tempfile::tempdir()?;

    let lock = std::fs::File::create(folder.path().join("lock"))?;
    lock.try_lock().expect("should lock");
    std::fs::create_dir(folder.path().join("keyspaces"))?;
    std::fs::write(folder.path().join("0.jnl"), [])?;
    std::fs::write(folder.path().join("version"), [])?;

    assert!(matches!(
        Database::builder(&folder).open(),
        Err(fjall::Error::Locked),
    ));

    Ok(())
}

/// An opening that saw no version marker, and takes the lock once another
/// has created the database and closed it, opens the database that is there.
#[test]
fn db_create_after_creation_opens_it() -> fjall::Result<()> {
    let folder = tempfile::tempdir()?;

    {
        let db = Database::create_or_recover(Database::builder(folder.path()).into_config())?;
        let tree = db.keyspace("default", KeyspaceCreateOptions::default)?;
        tree.insert("a", "b")?;
        db.persist(PersistMode::SyncAll)?;
    }

    let db = Database::create_new(Database::builder(folder.path()).into_config())?;
    let tree = db.keyspace("default", KeyspaceCreateOptions::default)?;
    assert_eq!(b"b", &*tree.get("a")?.expect("should exist"));

    Ok(())
}

/// A database of an older format, which has no lock file, is refused by
/// its version: the second by name, the first as one that does not parse.
#[test]
fn db_open_older_format_is_refused_by_version() {
    use fjall::FormatVersion;

    assert!(matches!(
        Database::builder("test_fixture/v1_keyspace").open(),
        Err(fjall::Error::InvalidVersion(None)),
    ));
    assert!(matches!(
        Database::builder("test_fixture/v2_keyspace").open(),
        Err(fjall::Error::InvalidVersion(Some(FormatVersion::V2))),
    ));
}

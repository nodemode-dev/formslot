use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;

use crate::discovery;

const MIGRATIONS: &[&str] = &[
    include_str!("migrations/001_corpus.sql"),
    include_str!("migrations/002_symbols.sql"),
    include_str!("migrations/003_dedup.sql"),
    include_str!("migrations/004_facts_family.sql"),
    include_str!("migrations/005_related.sql"),
    include_str!("migrations/006_slots.sql"),
    include_str!("migrations/007_slot_status.sql"),
    include_str!("migrations/008_memory.sql"),
    include_str!("migrations/009_search.sql"),
    include_str!("migrations/010_memory_owner_guard.sql"),
    include_str!("migrations/011_dense.sql"),
    include_str!("migrations/012_map_cache.sql"),
];

pub struct Store {
    conn: Connection,
}

pub fn describe(area: &str, e: rusqlite::Error) -> String {
    if e.sqlite_error_code() == Some(rusqlite::ErrorCode::DatabaseBusy) && discovery::index_running() {
        return format!("{area}: {}", discovery::INDEX_BUSY);
    }
    format!("{area}: {e}")
}

fn sql_err(e: rusqlite::Error) -> String {
    describe("store", e)
}

fn prepare_file(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }
    let mut options = std::fs::OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path).map_err(|e| format!("cannot create {}: {e}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("cannot set mode on {}: {e}", path.display()))?;
    }
    Ok(())
}

impl Store {
    pub fn open(path: &Path) -> crate::Result<Store> {
        prepare_file(path)?;
        #[cfg(feature = "dense")]
        crate::dense::register();
        let conn = Connection::open(path).map_err(sql_err)?;
        conn.busy_timeout(Duration::from_millis(5000)).map_err(sql_err)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA synchronous = NORMAL; \
             PRAGMA mmap_size = 268435456; PRAGMA cache_size = -65536; PRAGMA temp_store = MEMORY;",
        )
        .map_err(sql_err)?;
        conn.set_prepared_statement_cache_capacity(64);
        let mut store = Store { conn };
        store.migrate()?;
        Ok(store)
    }

    fn migrate(&mut self) -> crate::Result<()> {
        let current: i64 = self.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(sql_err)?;
        for (index, sql) in MIGRATIONS.iter().enumerate() {
            let target = (index + 1) as i64;
            if current >= target {
                continue;
            }
            let tx = self.conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).map_err(sql_err)?;
            let applied: i64 = tx.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(sql_err)?;
            if applied >= target {
                continue;
            }
            tx.execute_batch(sql).map_err(sql_err)?;
            tx.execute_batch(&format!("PRAGMA user_version = {target};")).map_err(sql_err)?;
            tx.commit().map_err(sql_err)?;
        }
        Ok(())
    }

    pub fn schema_version(&self) -> crate::Result<i64> {
        self.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(sql_err)
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    pub fn conn_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }
}

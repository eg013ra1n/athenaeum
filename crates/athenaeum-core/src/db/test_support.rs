//! Test-only helpers shared by the catalog's tests.

use rusqlite::limits::Limit;
use rusqlite::Connection;

/// The bound-parameter limit a guarded test connection runs with: SQLite's own
/// historical default, the number a statement may bind in older builds.
pub(crate) const LOWERED_VARIABLE_LIMIT: i32 = 999;

/// Lower `conn`'s `SQLITE_LIMIT_VARIABLE_NUMBER` to 999.
///
/// Why: GitHub issue #29 ("too many SQL variables" on a 160 000-frame catalog).
/// The bundled SQLite refuses to prepare a statement that binds more than
/// 32 766 values, and the bug only shows on a catalog that big. With this limit
/// set, any statement binding more than 999 values fails in the test exactly the
/// way it fails at 32 766 in production, so ~1 500 rows prove what 33 000 would.
/// Call it on the connection (or pool, see
/// `Database::new_for_test_with_lowered_variable_limit`) a test drives a path
/// through. The repo's chunk size, `crate::db::MAX_BIND_PARAMS` (900), stays under it.
pub(crate) fn lower_variable_limit(conn: &Connection) {
    conn.set_limit(Limit::SQLITE_LIMIT_VARIABLE_NUMBER, LOWERED_VARIABLE_LIMIT)
        .expect("lowering SQLITE_LIMIT_VARIABLE_NUMBER cannot fail with a valid limit");
}

/// Insert `count` `files` + `frames` rows (paths `{prefix}{i}.fits`, imagetyp
/// `Light`) in one transaction and return `(file_id, frame_id)` per frame, in
/// insertion order. The seed for the "more items than the lowered limit" tests.
pub(crate) fn seed_frames(conn: &Connection, prefix: &str, count: usize) -> Vec<(i64, i64)> {
    let tx = conn
        .unchecked_transaction()
        .expect("seed transaction opens");
    let mut out = Vec::with_capacity(count);
    {
        let mut file_stmt = tx
            .prepare(
                "INSERT INTO files (path, filename, size, modified_at, format, created_at)
                 VALUES (?1, ?2, 0, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z')",
            )
            .expect("file insert prepares");
        let mut frame_stmt = tx
            .prepare("INSERT INTO frames (file_id, imagetyp) VALUES (?1, 'Light')")
            .expect("frame insert prepares");
        for i in 0..count {
            file_stmt
                .execute(rusqlite::params![format!("{prefix}{i}.fits"), format!("{i}.fits")])
                .expect("file row inserts");
            let file_id = tx.last_insert_rowid();
            frame_stmt.execute([file_id]).expect("frame row inserts");
            out.push((file_id, tx.last_insert_rowid()));
        }
    }
    tx.commit().expect("seed commits");
    out
}

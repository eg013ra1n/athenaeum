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

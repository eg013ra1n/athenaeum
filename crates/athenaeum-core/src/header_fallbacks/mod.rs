//! Header-rule storage and the catalog's other uses of the rules. The rule types, defaults, validation and the resolver
//! live in `athenaeum-fits`; this module re-exports them at the old path and keeps what touches the settings table, the
//! catalog Apply, the calibration rescans and the Settings import/export.

pub mod apply;
pub(crate) mod calibration;
pub mod transfer;

pub use athenaeum_fits::header_fallbacks::*;

use rusqlite::Connection;
use std::collections::BTreeMap;

const SETTINGS_KEY: &str = crate::settings::keys::CATALOG_HEADER_FALLBACKS;

/// The stored rules, expanded and validated. No row reads the default. A default keyword the
/// stored document lacks is put back (D14); an unknown field id is skipped with a warning. A
/// document that does not decode, or does not validate, is an error.
pub fn load(conn: &Connection) -> anyhow::Result<HeaderFallbackConfig> {
    use anyhow::Context;
    let Some(raw) = crate::db::get_setting(conn, SETTINGS_KEY)? else {
        return Ok(HeaderFallbackConfig::default());
    };
    let doc: serde_json::Value =
        serde_json::from_str(&raw).context("the stored FITS keyword rules are not JSON")?;
    let serde_json::Value::Object(root) = doc else {
        anyhow::bail!("the stored FITS keyword rules are not an object");
    };
    let mut cfg = HeaderFallbackConfig { fields: BTreeMap::new() };
    match root.get("fields") {
        None | Some(serde_json::Value::Null) => {}
        Some(serde_json::Value::Object(map)) => {
            for (id, value) in map {
                let Ok(field) = serde_json::from_value::<HeaderField>(serde_json::Value::String(id.clone()))
                else {
                    tracing::warn!(
                        key = SETTINGS_KEY,
                        reason = %id,
                        "unknown field id in stored FITS keyword rules; skipped"
                    );
                    continue;
                };
                let mut rule: FieldRule = serde_json::from_value(value.clone())
                    .with_context(|| format!("the stored rule of {id} does not decode"))?;
                rule.order = fill_missing_defaults(field, rule.order);
                cfg.fields.insert(field, rule);
            }
        }
        Some(_) => anyhow::bail!("the stored FITS keyword rules have a `fields` that is not an object"),
    }
    Ok(validate(&cfg)?)
}

/// [`load`] for a scan: a document that cannot be used is logged and the defaults are scanned
/// with, so a bad settings row never stops a scan.
pub fn load_for_scan(conn: &Connection) -> HeaderFallbackConfig {
    match load(conn) {
        Ok(cfg) => cfg,
        Err(e) => {
            tracing::error!(
                key = SETTINGS_KEY,
                error = %format!("{e:#}"),
                "stored FITS keyword rules could not be read; using the default"
            );
            HeaderFallbackConfig::default()
        }
    }
}

/// Persist the rules in their compact form; a document equal to the defaults (nothing
/// reordered, nothing retired) deletes the row.
pub fn store(conn: &Connection, cfg: &HeaderFallbackConfig) -> anyhow::Result<()> {
    let compact = cfg.compact();
    if compact.fields.is_empty() {
        crate::db::delete_setting(conn, SETTINGS_KEY)?;
    } else {
        crate::db::set_setting(conn, SETTINGS_KEY, &serde_json::to_string(&compact)?)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg_with(field: HeaderField, order: &[&str]) -> HeaderFallbackConfig {
        let mut c = HeaderFallbackConfig::default();
        c.fields.insert(
            field,
            FieldRule { order: order.iter().map(|s| (*s).to_string()).collect(), retired: vec![] },
        );
        c
    }

    fn mem_conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL, updated_at TEXT)",
        )
        .unwrap();
        conn
    }

    fn stored(conn: &Connection) -> Option<String> {
        crate::db::get_setting(conn, SETTINGS_KEY).unwrap()
    }

    #[test]
    fn the_rules_name_the_settings_key_core_stores_them_under() {
        assert_eq!(athenaeum_fits::header_fallbacks::SETTINGS_KEY_IN_LOGS, SETTINGS_KEY);
    }

    #[test]
    fn defaults_are_not_written() {
        let conn = mem_conn();
        store(&conn, &HeaderFallbackConfig::default()).unwrap();
        assert_eq!(stored(&conn), None);
        // A stored row is deleted when the document returns to the defaults.
        store(&conn, &cfg_with(HeaderField::Gain, &["G2", "GAIN"])).unwrap();
        assert!(stored(&conn).is_some());
        store(&conn, &HeaderFallbackConfig::default()).unwrap();
        assert_eq!(stored(&conn), None);
    }

    #[test]
    fn store_writes_the_compact_form_and_load_expands_it() {
        let conn = mem_conn();
        store(&conn, &cfg_with(HeaderField::Gain, &["G2", "GAIN"])).unwrap();
        let raw: serde_json::Value = serde_json::from_str(&stored(&conn).unwrap()).unwrap();
        assert_eq!(raw["fields"].as_object().unwrap().len(), 1);
        let loaded = load(&conn).unwrap();
        assert_eq!(loaded.fields.len(), 12);
        assert_eq!(loaded.order(HeaderField::Gain), ["G2", "GAIN"]);
    }

    #[test]
    fn load_inserts_a_default_keyword_the_stored_doc_lacks() {
        let conn = mem_conn();
        crate::db::set_setting(
            &conn,
            SETTINGS_KEY,
            r#"{"fields":{"ccdTemp":{"order":["MY-TEMP","CCD-TEMP"],"retired":[]},"exptime":{"order":["X","EXPOSURE"]}}}"#,
        )
        .unwrap();
        let c = load(&conn).unwrap();
        assert_eq!(c.order(HeaderField::CcdTemp), ["MY-TEMP", "CCD-TEMP", "DET-TEMP"]);
        assert_eq!(c.order(HeaderField::Exptime), ["EXPTIME", "X", "EXPOSURE"]);
    }

    #[test]
    fn load_skips_an_unknown_field_id_with_a_warning() {
        let conn = mem_conn();
        crate::db::set_setting(
            &conn,
            SETTINGS_KEY,
            r#"{"fields":{"future":{"order":["Z"]},"gain":{"order":["G2","GAIN"]}}}"#,
        )
        .unwrap();
        let c = load(&conn).unwrap();
        assert_eq!(c.order(HeaderField::Gain), ["G2", "GAIN"]);
        assert_eq!(c.fields.len(), 12);
    }

    #[test]
    fn load_with_no_row_is_the_default() {
        assert_eq!(load(&mem_conn()).unwrap(), HeaderFallbackConfig::default());
    }

    #[test]
    fn load_for_scan_falls_back_to_defaults_on_garbage() {
        let conn = mem_conn();
        for bad in ["not json", "[]", r#"{"fields":{"gain":{"order":["A=B","GAIN"]}}}"#] {
            crate::db::set_setting(&conn, SETTINGS_KEY, bad).unwrap();
            assert!(load(&conn).is_err(), "{bad}");
            assert_eq!(load_for_scan(&conn), HeaderFallbackConfig::default(), "{bad}");
        }
    }
}

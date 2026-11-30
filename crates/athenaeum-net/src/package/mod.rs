//! Package format: a portable directory of payload files plus an NDJSON
//! manifest (Stage I personal sync, task A3).
//!
//! A *package* is a self-describing on-disk bundle a peer can fetch and ingest
//! without the producer's database:
//!
//! ```text
//! <package_dir>/
//!   manifest.ndjson        one ManifestRecord per line (compact JSON, v:1)
//!   <rel_path>...          the payload files the manifest points at
//! ```
//!
//! [`write_package`] copies payload files into a destination directory, writes
//! the manifest, and returns a [`PackageAnnounce`](crate::sharing::types::PackageAnnounce)
//! describing the bundle. [`read_manifest`] parses it back and
//! [`validate_package`] re-verifies every payload against its record (existence,
//! byte size, full-content xxh3).
//!
//! Scope: no container/zip (that lives in the transport, task A5), no DB access.
//! The `root_hash` in the announce is a producer-defined placeholder here — task
//! A5 swaps in the iroh collection hash behind the same opaque string field.
//!
//! This module is intentionally ungated: it pulls no render/solver dependency
//! and compiles in the headless (`--no-default-features`) build.

use std::fs::File;
use std::io::Read;
use std::path::{Component, Path};

use anyhow::{bail, Context, Result};
use xxhash_rust::xxh3::Xxh3;

mod manifest;
mod reader;
mod writer;

#[cfg(test)]
mod tests;

pub use manifest::{ManifestRecord, PayloadKind, ProjectStamp, MANIFEST_VERSION};
pub use reader::{read_manifest, validate_package};
// `validate_rel_path` / `validate_package_id` are defined below and re-exported
// implicitly (same module); listed here for discoverability alongside the reader.
pub use writer::{
    stage_payload, write_manifest, write_package, write_package_with_root_hash, RootHashProvider,
    StageCancelled, StagedPayload,
};

/// Name of the manifest file inside a package directory.
pub const MANIFEST_FILENAME: &str = "manifest.ndjson";

/// Validate that `rel_path` is safe to join onto a base directory: relative,
/// with no root/prefix component and no `..` (parent-dir escape).
///
/// Shared by every path in the codebase that joins an **untrusted, wire- or
/// record-supplied** relative path onto a base directory — a value must never
/// be allowed to resolve outside that base:
/// - [`writer::write_package_with_root_hash`] validates each manifest
///   record's `rel_path` before copying the source file to `dest_dir.join(rel)`.
/// - `sharing::iroh::blobs::fetch_collection_to_dir` validates each downloaded
///   collection's entry name before exporting to `dest_dir.join(name)` — the
///   collection is peer-supplied, so its names are exactly as untrusted as a
///   manifest record's `rel_path`.
///
/// A single check, not duplicated: `Path::join` on Unix silently **replaces**
/// the base when the joined component is absolute (e.g.
/// `dest.join("/etc/x")` == `/etc/x`), and does nothing to stop `../../x`
/// climbing out of `dest` — both must be rejected before the join, not after.
pub fn validate_rel_path(rel_path: &str) -> Result<()> {
    // Reject Windows separators / prefixes independent of host platform. On a
    // Unix build `Path::components` parses `..\..\x` and `C:\x` as a *single*
    // `Component::Normal`, so they would slip past the component check below and
    // then traverse if the file ever landed on a Windows receiver. A wire
    // `rel_path` is always forward-slash by contract, so a backslash, a
    // drive-letter, or a UNC prefix is never legitimate (finding L1).
    if rel_path.contains('\\') {
        bail!("rel_path must not contain a backslash separator: {}", rel_path);
    }
    // Check every '/'-separated segment, not just the head of the string: a
    // mid-path segment like the "C:" in "a/C:/x.fits" parses as an ordinary
    // `Component::Normal` (a Windows prefix is only recognized at position 0),
    // so it passes the component check below too — and a component-by-component
    // `PathBuf::push` (as `sync::ingest::native_rel_path` does) replaces
    // everything accumulated so far the moment it reaches that segment,
    // escaping the base it was joined onto.
    if rel_path.split('/').any(|seg| {
        let b = seg.as_bytes();
        b.len() >= 2 && b[1] == b':' && b[0].is_ascii_alphabetic()
    }) {
        bail!("rel_path must not carry a drive-letter prefix: {}", rel_path);
    }

    let rel = Path::new(rel_path);
    if rel
        .components()
        .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
    {
        bail!(
            "rel_path must be relative with no '..'/root components: {}",
            rel_path
        );
    }
    Ok(())
}

/// Validate that a peer-supplied `package_id` is safe to use as a single path
/// segment (the receiver builds its per-package staging directory by joining the
/// wire `package_id` onto the staging root).
///
/// Unlike [`validate_rel_path`] (which permits nested forward-slash paths), a
/// `package_id` must be exactly **one** filesystem-safe component. `Path::join`
/// on an absolute or `..`-laden component escapes the base — so an unvalidated
/// `package_id` of `"/Users/victim/Library/LaunchAgents"` or `"../../x"` would
/// place the entire fetched package at an attacker-chosen path (arbitrary file
/// write / RCE, finding C1). The producer always mints a v4 UUID, so the safe
/// alphabet is `[A-Za-z0-9._-]` with `.`/`..` and the empty string excluded;
/// anything carrying a separator, root, drive letter, NUL, or other character
/// is rejected before it is ever used as a path.
pub fn validate_package_id(package_id: &str) -> Result<()> {
    if package_id.is_empty() {
        bail!("package_id must not be empty");
    }
    if package_id == "." || package_id == ".." {
        bail!("package_id must not be a relative-directory component: {package_id}");
    }
    if !package_id
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        bail!(
            "package_id must be a single safe path segment ([A-Za-z0-9._-]): {package_id}"
        );
    }
    Ok(())
}

/// Full-content xxh3-64 of a file, lowercase 16-char hex — THE full-file hash
/// of the codebase: the package manifest, the transfer dedup confirm, the
/// master duplicate key (`files.strong_hash`) and deep verify all store or
/// compare this exact format.
///
/// Deliberately distinct from `duplicates::compute_xxhash` in `athenaeum-core`, which
/// SAMPLES (first/middle/last 512 KB) for fast move-verify and the transfer
/// dedup pre-check. Sampling cannot decide identity: two ERP-produced masters
/// differ by ONE Float32 pixel — 4 bytes in 77 MiB — and a sampling scheme's
/// chance of noticing tracks the fraction of the file it reads (spec
/// `2026-08-27-duplicate-detection-design.md` §2.5). A manifest must catch
/// corruption anywhere in the file. So this streams every byte, in 4 MiB
/// reads — large reads matter on the network storage these libraries live on.
///
/// Streaming xxh3 is read-size independent: the digest equals a one-shot
/// `xxh3_64` over the whole file whatever the buffer (pinned by
/// `tests::xxh3_full_file_is_read_size_independent`), which is what lets the
/// 8 KiB compare loop of `duplicates::verify_byte_identical_hashing` in `athenaeum-core`
/// bank the same value.
pub fn xxh3_full_file(path: &Path) -> Result<String> {
    let mut file = File::open(path).with_context(|| format!("open {} for hashing", path.display()))?;
    let mut hasher = Xxh3::new();
    let mut buf = vec![0u8; 4 * 1024 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .with_context(|| format!("read {} for hashing", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:016x}", hasher.digest()))
}

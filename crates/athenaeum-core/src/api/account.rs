//! Account command handlers (task B4). Thin Tauri/Axum wrappers call these; the
//! logic lives here so both backends stay identical.
//!
//! Composition of the [`crate::account`] building blocks:
//! - [`HubClient`] against `account.hub_url`,
//! - the shared [`DeviceKey`] (== the sync transport identity),
//! - the OS-keychain [`TokenStore`] (token never in DB / logs).
//!
//! Non-secret account state (`account.email` / `account.device_id` /
//! `account.role`) is persisted in the `settings` table so [`status`] resolves
//! **offline**; the device token lives in the keychain only.
//!
//! # Sign-out is local-only
//!
//! [`sign_out`] drops the local token and clears persisted state but does **not**
//! server-revoke this device. Rationale: a network blip during sign-out must
//! never trap the user in a half-signed-out state, and a local token drop is
//! immediate and reliable. The device stays listed on the hub and can be
//! explicitly revoked from any signed-in device via [`revoke_device`]. A `401`
//! from any authed call additionally clears the local session automatically.

use std::path::PathBuf;

use crate::account::{
    default_device_name, AccountClientError, AccountDevice, AccountStatus, DeviceCapability,
    DeviceKey, HubClient, TokenStore,
};
use crate::api::{db, ApiError};
use crate::services::ServiceContext;
use crate::settings::{defaults, keys};

/// Resolved, DB-free account configuration for one call.
struct AccountConfig {
    hub_url: String,
    hub_host: String,
    sync_dir: PathBuf,
    account_dir: PathBuf,
}

impl AccountConfig {
    /// Build the [`TokenStore`] for this hub (keychain account = hub host; the
    /// 0600 file fallback lives beside the catalog under `account/`).
    ///
    /// **Dev builds are file-only.** A debug binary's code signature is ad-hoc
    /// and changes on every rebuild, so macOS can never persist an "Always
    /// Allow" keychain grant for it — the keychain prompt re-fires after every
    /// `cargo build`, and a stored grant is unreachable anyway. The 0600 file
    /// (the exact fallback production uses when the keychain is unavailable)
    /// is strictly better for development: no prompts, token still never in
    /// the DB or logs. Release builds keep the keychain-first behavior; a
    /// keychain-stored token from a prior release run is simply not seen by a
    /// dev build (one re-login when switching), never migrated or deleted.
    ///
    /// A release build is file-only too when [`TOKEN_STORE_ENV`] is `file`:
    /// the acceptance harness starts locally built release servers whose
    /// ad-hoc signature changes on every rebuild, so the keychain prompt
    /// re-fired on every lab run (owner, 2026-10-17).
    fn token_store(&self) -> TokenStore {
        let file = self
            .account_dir
            .join(format!("token_{}", sanitize(&self.hub_host)));
        if cfg!(debug_assertions)
            || file_only_requested(std::env::var(TOKEN_STORE_ENV).ok().as_deref())
        {
            return TokenStore::file_only(self.hub_host.clone(), file);
        }
        TokenStore::new(self.hub_host.clone(), file)
    }
}

/// `ATHENAEUM_TOKEN_STORE=file` keeps a release build off the OS keychain
/// (the 0600 file only), for locally built headless servers.
const TOKEN_STORE_ENV: &str = "ATHENAEUM_TOKEN_STORE";

/// Whether [`TOKEN_STORE_ENV`]'s value asks for the file-only store. Logged
/// once per process when it does; any other non-empty value is ignored with a
/// `warn!`, never guessed.
fn file_only_requested(value: Option<&str>) -> bool {
    static LOGGED: std::sync::Once = std::sync::Once::new();
    match value.map(str::trim) {
        Some(v) if v.eq_ignore_ascii_case("file") => {
            LOGGED.call_once(|| {
                tracing::info!(
                    "token store: file only ({TOKEN_STORE_ENV}=file), the OS keychain is not used"
                )
            });
            true
        }
        None | Some("") => false,
        Some(other) => {
            LOGGED.call_once(|| {
                tracing::warn!(
                    value = other,
                    "token store: unknown {TOKEN_STORE_ENV} value ignored (only `file` is recognised)"
                )
            });
            false
        }
    }
}

/// Read `account.hub_url` + resolve the data dirs, dropping the DB borrow before
/// the caller awaits any network I/O.
fn resolve_config(ctx: &ServiceContext) -> Result<AccountConfig, ApiError> {
    let db = db(ctx)?;
    let hub_url = {
        let conn = db.conn();
        ctx.settings
            .get_with_precedence(&conn, keys::ACCOUNT_HUB_URL, defaults::ACCOUNT_HUB_URL)?
    };
    let db_path = db.path().to_path_buf();
    let parent = db_path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();
    Ok(AccountConfig {
        hub_host: hub_host(&hub_url),
        hub_url,
        // The device key MUST be the transport's key — the same `<db_parent>/sync`
        // identity dir the node binds under (`api::sync::sync_dirs`'s
        // `identity_dir`, which never follows the configurable transfer folders),
        // one identity.
        sync_dir: parent.join("sync"),
        account_dir: parent.join("account"),
    })
}

/// Extract the host from a hub URL for keychain scoping; falls back to the raw
/// string if it does not parse.
fn hub_host(url: &str) -> String {
    reqwest::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_else(|| url.to_string())
}

/// Filesystem-safe token-file discriminator.
fn sanitize(host: &str) -> String {
    host.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

// ── settings-backed account state ───────────────────────────────────────────

fn read_state(ctx: &ServiceContext, key: &str) -> Result<Option<String>, ApiError> {
    let db = db(ctx)?;
    let conn = db.conn();
    let v = crate::db::get_setting(&conn, key)?;
    Ok(v.filter(|s| !s.is_empty()))
}

fn write_state(ctx: &ServiceContext, key: &str, value: &str) -> Result<(), ApiError> {
    let db = db(ctx)?;
    let conn = db.conn();
    crate::db::set_setting(&conn, key, value)?;
    Ok(())
}

fn clear_state(ctx: &ServiceContext, key: &str) -> Result<(), ApiError> {
    let db = db(ctx)?;
    let conn = db.conn();
    crate::db::delete_setting(&conn, key)?;
    Ok(())
}

/// Drop the local token + clear persisted account identity (email / device id).
/// Used by [`sign_out`] and on any `401` from the hub.
fn clear_local_session(ctx: &ServiceContext, cfg: &AccountConfig) -> Result<(), ApiError> {
    cfg.token_store()
        .delete()
        .map_err(|e| ApiError::Internal(format!("clear token: {e:#}")))?;
    clear_state(ctx, keys::ACCOUNT_EMAIL)?;
    clear_state(ctx, keys::ACCOUNT_DEVICE_ID)?;
    clear_sync_caches(ctx)?;
    // A6 fix round 3: the live session's account id belongs to this
    // sign-in; the next one learns its own from its first hello.
    {
        let database = crate::api::db(ctx)?;
        crate::db::collab_live::clear_account_id(&database.conn())
            .map_err(|e| ApiError::Internal(format!("clear account id: {e:#}")))?;
    }
    Ok(())
}

/// Clear the sync pairing caches (peer + relay map; task M1 review minor (a)).
/// A signed-out device must not keep offering a stale peer/relay-map cache to
/// the next sign-in's resolution. Extracted into its own function so it is
/// unit-testable without exercising [`clear_local_session`]'s keychain call.
fn clear_sync_caches(ctx: &ServiceContext) -> Result<(), ApiError> {
    clear_state(ctx, keys::SYNC_CACHED_PEER)?;
    clear_state(ctx, keys::SYNC_CACHED_RELAYS)?;
    Ok(())
}

/// Map a client error to an `ApiError` carrying an actionable message.
fn map_client_err(e: AccountClientError) -> ApiError {
    match e {
        AccountClientError::RateLimited => {
            ApiError::Invalid("Too many requests — wait a minute and try again.".into())
        }
        AccountClientError::Unauthorized => {
            ApiError::SignedOut("Signed out or device revoked — sign in again.".into())
        }
        AccountClientError::SecondPrimary(m) => ApiError::Conflict(m),
        AccountClientError::DeviceConflict(m) => ApiError::Conflict(m),
        AccountClientError::PeerValidation(m) => ApiError::Invalid(m),
        // Fixed, actionable message so the rename UI can suggest a suffix.
        AccountClientError::DuplicateName => ApiError::Invalid("name already in use".into()),
        AccountClientError::BadRequest(m) => ApiError::Invalid(m),
        AccountClientError::NotFound(m) => ApiError::NotFound(m),
        AccountClientError::Forbidden => {
            ApiError::Forbidden("The account's role may not perform this action.".into())
        }
        // `HubClient` (this module's account api) never produces this variant —
        // only `collab::hub_client::CollabClient`'s per-frame calls do (see
        // `api::collab::client_err`) — but the match must stay exhaustive.
        AccountClientError::CollabApiOutdated => {
            ApiError::Conflict(crate::account::client::COLLAB_API_OUTDATED_MSG.into())
        }
        // Ditto: `Http`/`Gone`/`Decode`/`SessionGone`/`VersionConflict` are
        // collab v3 live-exchange variants `HubClient` never produces either.
        AccountClientError::Http { message, .. }
        | AccountClientError::Gone(message)
        | AccountClientError::Decode(message) => {
            ApiError::Internal(format!("Hub request failed: {message}"))
        }
        AccountClientError::SessionGone => ApiError::Internal("hub session expired".into()),
        AccountClientError::VersionConflict { content_version } => ApiError::Conflict(format!(
            "version_conflict: the hub has content version {content_version}"
        )),
        // A6 collab refusals — `HubClient` never produces them either.
        AccountClientError::PublishingDevice { device_name, .. } => ApiError::Conflict(
            crate::account::client::publishing_device_msg(device_name.as_deref()),
        ),
        AccountClientError::NotPublishingDevice { device_name, .. } => ApiError::Conflict(
            crate::account::client::not_publishing_device_msg(device_name.as_deref()),
        ),
        AccountClientError::Network(m) => ApiError::Internal(format!("Hub request failed: {m}")),
    }
}

/// As [`map_client_err`], but tuned for the `/auth/verify` response: a 401
/// there means "wrong or expired code" — the caller is mid sign-in, not
/// signed-out-and-revoked, so the generic [`ApiError::SignedOut`] message
/// would be actively misleading (there is no session to be "out" of yet).
fn map_verify_err(e: AccountClientError) -> ApiError {
    match e {
        AccountClientError::Unauthorized => ApiError::Invalid("Wrong or expired code.".into()),
        other => map_client_err(other),
    }
}

/// As [`map_client_err`], but a `401` first clears the local session so the app
/// reflects the signed-out state on the next [`status`] poll.
fn map_authed_err(ctx: &ServiceContext, cfg: &AccountConfig, e: AccountClientError) -> ApiError {
    if matches!(e, AccountClientError::Unauthorized) {
        if let Err(clear_err) = clear_local_session(ctx, cfg) {
            tracing::warn!(error = %clear_err, "failed to clear local session after 401");
        }
    }
    map_client_err(e)
}

/// Load the local token or fail with a typed signed-out error.
fn require_token(cfg: &AccountConfig) -> Result<String, ApiError> {
    cfg.token_store()
        .load()
        .map_err(|e| ApiError::Internal(format!("load token: {e:#}")))?
        .ok_or_else(|| ApiError::SignedOut("Not signed in.".into()))
}

// ── commands ────────────────────────────────────────────────────────────────

/// Request an email OTP for `email`. Always succeeds when the hub accepts the
/// request (the hub returns 204 whether or not the email exists — no user
/// enumeration).
pub async fn sign_in_start(ctx: &ServiceContext, email: String) -> Result<(), ApiError> {
    let email = email.trim().to_string();
    if email.is_empty() {
        return Err(ApiError::Invalid("Email is required.".into()));
    }
    let cfg = resolve_config(ctx)?;
    let client = HubClient::new(&cfg.hub_url).map_err(map_client_err)?;
    client.request_otp(&email).await.map_err(map_client_err)?;
    tracing::info!(hub = %cfg.hub_host, "otp requested");
    Ok(())
}

/// Verify the OTP, register this device (its shared pubkey) with the hub, store
/// the returned device token in the keychain, and persist account identity.
pub async fn sign_in_verify(
    ctx: &ServiceContext,
    email: String,
    code: String,
) -> Result<AccountStatus, ApiError> {
    let email = email.trim().to_string();
    let code = code.trim().to_string();
    if email.is_empty() || code.is_empty() {
        return Err(ApiError::Invalid("Email and code are required.".into()));
    }
    let cfg = resolve_config(ctx)?;

    // The SAME key the sync transport binds — never a second identity.
    let key = DeviceKey::load_or_create_in(&cfg.sync_dir)
        .map_err(|e| ApiError::Internal(format!("device key: {e:#}")))?;

    let client = HubClient::new(&cfg.hub_url).map_err(map_client_err)?;
    let resp = client
        .verify(
            &email,
            &code,
            &key.pubkey_base64(),
            &default_device_name("athenaeum", &key.node_id_hex()),
            DeviceCapability::Athenaeum,
        )
        .await
        .map_err(map_verify_err)?;

    cfg.token_store()
        .store(&resp.device_token)
        .map_err(|e| ApiError::Internal(format!("store token: {e:#}")))?;

    write_state(ctx, keys::ACCOUNT_EMAIL, &email)?;
    write_state(ctx, keys::ACCOUNT_DEVICE_ID, &resp.device_id)?;

    // Sign-in changed the hub credentials → nudge the shared iroh node (if already
    // bound, e.g. a dev-ticket session upgrading to an account) to re-resolve its
    // relay map now instead of waiting for the hourly tick (T8, H2). A no-op when
    // the node isn't bound yet — the eventual lazy bind resolves fresh relays.
    if let Some(node) = ctx.iroh_node.lock().await.as_ref() {
        node.request_relay_refresh();
    }

    tracing::info!(hub = %cfg.hub_host, device_id = %resp.device_id, "device signed in");
    build_status(ctx, &cfg)
}

/// This device's account state — resolvable offline from the keychain + settings.
///
/// `build_status` reads the OS keychain, which is blocking FFI
/// (`SecKeychainFindGenericPassword` / the Windows Credential Manager call)
/// and — on an unsigned release binary with nobody at the keyboard to answer
/// a permission prompt — can block for a long time; [`TokenStore::load`]'s
/// bounded probe caps that at a few seconds, but even a few seconds spent
/// directly on an async worker thread starves every other request the
/// runtime is serving concurrently (this is what wedged the whole web server,
/// docs/backlog-v0.6.5.md item 4b). `block_in_place` moves the call off the
/// worker for the duration of the (now-bounded) blocking read, but it only
/// works — and only needs to run — inside a multi-thread runtime; a
/// current-thread runtime (e.g. some embeddings/tests) has nowhere else to
/// put the work, so it just calls `build_status` directly.
pub async fn status(ctx: &ServiceContext) -> Result<AccountStatus, ApiError> {
    let cfg = resolve_config(ctx)?;
    let is_multi_thread = tokio::runtime::Handle::try_current()
        .map(|h| h.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread)
        .unwrap_or(false);
    if is_multi_thread {
        tokio::task::block_in_place(|| build_status(ctx, &cfg))
    } else {
        build_status(ctx, &cfg)
    }
}

/// Assemble [`AccountStatus`] from local state (no network).
fn build_status(ctx: &ServiceContext, cfg: &AccountConfig) -> Result<AccountStatus, ApiError> {
    let signed_in = cfg
        .token_store()
        .load()
        .map_err(|e| ApiError::Internal(format!("load token: {e:#}")))?
        .is_some();
    let (email, device_id) = if signed_in {
        (
            read_state(ctx, keys::ACCOUNT_EMAIL)?,
            read_state(ctx, keys::ACCOUNT_DEVICE_ID)?,
        )
    } else {
        (None, None)
    };
    Ok(AccountStatus {
        signed_in,
        email,
        device_id,
        // The app is always a full mesh peer.
        capability: DeviceCapability::Athenaeum,
        hub_url: cfg.hub_url.clone(),
    })
}

/// Local-only sign-out (see module docs). Idempotent.
pub async fn sign_out(ctx: &ServiceContext) -> Result<(), ApiError> {
    // The live exchange leaves presence and stops first (P28), while the
    // token still authenticates nothing it needs; the node then serves
    // nothing more.
    #[cfg(all(feature = "render", feature = "solver"))]
    crate::api::collab_live::on_sign_out(ctx).await;
    let cfg = resolve_config(ctx)?;
    clear_local_session(ctx, &cfg)?;
    tracing::info!(hub = %cfg.hub_host, "signed out (local)");
    Ok(())
}

/// The account's registered devices (fresh from the hub).
pub async fn list_devices(ctx: &ServiceContext) -> Result<Vec<AccountDevice>, ApiError> {
    let cfg = resolve_config(ctx)?;
    let token = require_token(&cfg)?;
    let client = HubClient::new(&cfg.hub_url).map_err(map_client_err)?;
    client
        .list_devices(&token)
        .await
        .map_err(|e| map_authed_err(ctx, &cfg, e))
}

/// Shared body of [`revoke_device`] / [`revoke_device_retire`]: the hub call
/// plus the self-revoke local-session cleanup. Returns the resolved config
/// so each caller can log its own distinct message.
async fn revoke_device_call(
    ctx: &ServiceContext,
    device_id: &str,
    retire: bool,
) -> Result<AccountConfig, ApiError> {
    let cfg = resolve_config(ctx)?;
    let token = require_token(&cfg)?;
    let client = HubClient::new(&cfg.hub_url).map_err(map_client_err)?;
    client
        .revoke_device(&token, device_id, retire)
        .await
        .map_err(|e| map_authed_err(ctx, &cfg, e))?;
    // If we just revoked ourselves, reflect it locally.
    if read_state(ctx, keys::ACCOUNT_DEVICE_ID)?.as_deref() == Some(device_id) {
        clear_local_session(ctx, &cfg)?;
    }
    Ok(cfg)
}

/// Revoke a device by id (this device or a peer).
pub async fn revoke_device(ctx: &ServiceContext, device_id: String) -> Result<(), ApiError> {
    let cfg = revoke_device_call(ctx, &device_id, false).await?;
    tracing::info!(hub = %cfg.hub_host, device_id = %device_id, "device revoked");
    Ok(())
}

/// Revoke AND retire a device by id (spec §9.5, the device-replace flow): a
/// permanent "will never sign in again" mark, distinct from a plain revoke,
/// so the storage marker's former owner is never re-offered for replace.
pub async fn revoke_device_retire(ctx: &ServiceContext, device_id: String) -> Result<(), ApiError> {
    let cfg = revoke_device_call(ctx, &device_id, true).await?;
    tracing::info!(hub = %cfg.hub_host, device_id = %device_id, retire = true, "device retired");
    Ok(())
}

/// Rename a device by id (this device or a peer). A hub 409 (the name collides
/// with another active device in the account) surfaces as
/// [`ApiError::Invalid`]`("name already in use")` so the UI can suggest a
/// suffix. Returns a refreshed [`AccountStatus`].
pub async fn rename_device(
    ctx: &ServiceContext,
    device_id: String,
    name: String,
) -> Result<AccountStatus, ApiError> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err(ApiError::Invalid("Name is required.".into()));
    }
    let cfg = resolve_config(ctx)?;
    let token = require_token(&cfg)?;
    let client = HubClient::new(&cfg.hub_url).map_err(map_client_err)?;
    client
        .rename_device(&token, &device_id, &name)
        .await
        .map_err(|e| map_authed_err(ctx, &cfg, e))?;
    tracing::info!(hub = %cfg.hub_host, device_id = %device_id, "device renamed");
    build_status(ctx, &cfg)
}

// ── sync relay resolution seam (task M1) ────────────────────────────────────
//
// The app's sender resolves its relays through `crate::sync::pairing`, exactly
// like Perseus. This helper gathers the settings/keychain credentials that
// resolver needs; it lives here (not in `api::sync`) because it reads the same
// `AccountConfig` + `TokenStore` the account commands use.

/// This device's id as the hub encodes it: standard base64 of its device
/// pubkey (P3) — the SAME identity the sync transport binds (`cfg.sync_dir`
/// == `api::sync::sync_dirs`'s `identity_dir`), so it never diverges from
/// what the hub's `device` field (and `GET /devices`' `pubkey`) name. Never
/// requires a bound iroh node — the key is loaded (or created) straight off
/// disk.
pub(crate) fn own_device_id(ctx: &ServiceContext) -> Result<String, ApiError> {
    let cfg = resolve_config(ctx)?;
    let key = DeviceKey::load_or_create_in(&cfg.sync_dir)
        .map_err(|e| ApiError::Internal(format!("device key: {e:#}")))?;
    Ok(key.pubkey_base64())
}

/// The signed-in hub credentials `(hub_url, token)`, or `None` when signed out.
/// Used to fetch the relay map for the sync transport.
pub fn hub_credentials(ctx: &ServiceContext) -> Result<Option<(String, String)>, ApiError> {
    let cfg = resolve_config(ctx)?;
    let token = cfg
        .token_store()
        .load()
        .map_err(|e| ApiError::Internal(format!("load token: {e:#}")))?;
    Ok(token.map(|t| (cfg.hub_url.clone(), t)))
}

/// Test-only: write a device token through the SAME [`resolve_config`] +
/// [`AccountConfig::token_store`] path the account commands use, so
/// [`hub_credentials`] sees this node as signed in.
/// Lives here rather than in a sibling test module so it reuses the private
/// path-resolution logic instead of duplicating the sanitize/file-name derivation.
#[cfg(test)]
pub(crate) fn store_token_for_test(ctx: &ServiceContext, token: &str) -> Result<(), ApiError> {
    let cfg = resolve_config(ctx)?;
    cfg.token_store()
        .store(token)
        .map_err(|e| ApiError::Internal(format!("store test token: {e:#}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The desktop builds carry the OS keychain: `athenaeum-net`'s `keychain` feature is switched on by this
    /// crate's manifest. A manifest that drops it would silently move the hub token of a macOS or Windows
    /// install into a file, so the compiled-in switch is pinned here.
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    #[test]
    fn desktop_builds_keep_the_os_keychain() {
        assert!(
            crate::account::token_store::KEYCHAIN_COMPILED,
            "athenaeum-core must enable athenaeum-net/keychain"
        );
    }

    /// Dev builds must NEVER touch the OS keychain: an ad-hoc-signed debug
    /// binary can't hold a keychain ACL grant, so the prompt re-fires on every
    /// rebuild (owner pain, 2026-07-10). This pins the `debug_assertions`
    /// branch of [`AccountConfig::token_store`]: the token round-trips through
    /// the 0600 file. (No classic RED run for this test — against the old code
    /// it would have written a credential into the developer's real login
    /// keychain as a side effect; test compiles with `debug_assertions` on, so
    /// it exercises exactly the dev branch.)
    #[test]
    fn dev_token_store_is_file_only_never_keychain() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = AccountConfig {
            hub_url: "https://projects.artfrom.space/api/v1".into(),
            hub_host: "projects.artfrom.space".into(),
            sync_dir: dir.path().join("sync"),
            account_dir: dir.path().to_path_buf(),
        };
        let store = cfg.token_store();
        store.store("dev-token-xyz").unwrap();
        let file = dir.path().join("token_projects.artfrom.space");
        let on_disk = std::fs::read_to_string(&file)
            .expect("debug builds must store the token in the 0600 file, not the keychain");
        assert_eq!(on_disk.trim(), "dev-token-xyz");
        assert_eq!(store.load().unwrap().as_deref(), Some("dev-token-xyz"));
        store.delete().unwrap();
        assert!(!file.exists(), "delete removes the file");
    }

    /// `ATHENAEUM_TOKEN_STORE=file` (any case, trimmed) is the one value that
    /// keeps a release build off the keychain; unset, empty or anything else
    /// leaves the keychain-first default. Pure on the value, so the test never
    /// touches the process environment.
    #[test]
    fn token_store_env_only_file_requests_file_only() {
        assert!(file_only_requested(Some("file")));
        assert!(file_only_requested(Some(" FILE ")));
        assert!(!file_only_requested(None));
        assert!(!file_only_requested(Some("")));
        assert!(!file_only_requested(Some("keychain")));
    }

    /// Fix (B4 review, minor #1): a wrong/expired OTP code must read as a
    /// code problem, not "you're signed out" — the user is mid sign-in, there
    /// is no session to be out of. Guards against `map_verify_err` regressing
    /// back to a bare `map_client_err` delegation (its pre-fix RED state).
    #[test]
    fn verify_401_maps_to_wrong_code_message_not_signed_out() {
        let err = map_verify_err(AccountClientError::Unauthorized);
        match err {
            ApiError::Invalid(msg) => {
                assert!(
                    msg.to_lowercase().contains("code"),
                    "verify-401 message should mention the code, got: {msg}"
                );
            }
            other => panic!("expected ApiError::Invalid (wrong-code), got {other:?}"),
        }
    }

    /// The generic (non-verify) 401 mapping is unchanged: any OTHER authed call
    /// (list_devices/revoke/set_role) still reads as SignedOut.
    #[test]
    fn generic_401_still_maps_to_signed_out() {
        assert!(matches!(
            map_client_err(AccountClientError::Unauthorized),
            ApiError::SignedOut(_)
        ));
    }

    /// Cross-account pubkey conflict on verify still surfaces as a conflict,
    /// carrying the hub's message.
    #[test]
    fn verify_409_maps_to_conflict_with_message() {
        let err = map_verify_err(AccountClientError::DeviceConflict(
            "device public key already registered".into(),
        ));
        match err {
            ApiError::Conflict(msg) => assert_eq!(msg, "device public key already registered"),
            other => panic!("expected ApiError::Conflict, got {other:?}"),
        }
    }

    /// Task M1 review minor (a): sign-out (via `clear_sync_caches`, the piece of
    /// `clear_local_session` that doesn't touch the keychain) must also drop the
    /// sync pairing caches — a signed-out device must not keep offering a stale
    /// peer/relay-map cache to whatever signs in next.
    #[test]
    fn clear_sync_caches_removes_peer_and_relay_settings() {
        use crate::cache::MemoryImageCache;
        use crate::services::compute_queue::ComputeQueue;
        use crate::services::operation_queue::OperationQueue;
        use crate::settings::SettingsManager;
        use std::collections::HashMap;
        #[cfg(all(feature = "render", feature = "solver"))]
        use std::sync::RwLock;
        use std::sync::{Arc, Mutex, OnceLock};

        let tmp = tempfile::tempdir().unwrap();
        let database = crate::db::Database::new(tmp.path().join("catalog.db")).unwrap();
        {
            let conn = database.conn();
            crate::db::set_setting(&conn, keys::SYNC_CACHED_PEER, &"aa".repeat(32)).unwrap();
            crate::db::set_setting(
                &conn,
                keys::SYNC_CACHED_RELAYS,
                "https://relay1.example.org",
            )
            .unwrap();
        }
        let db_cell = OnceLock::new();
        let _ = db_cell.set(database);
        let ctx = ServiceContext {
            db: db_cell,
            settings: Arc::new(SettingsManager::new()),
            memory_cache: Arc::new(Mutex::new(MemoryImageCache::new(10, 5))),
            active_scans: Arc::new(Mutex::new(HashMap::new())),
            active_exports: Arc::new(Mutex::new(HashMap::new())),
            active_analyses: Arc::new(Mutex::new(HashMap::new())),
            active_plate_solves: Arc::new(Mutex::new(HashMap::new())),
            active_archives: Arc::new(Mutex::new(HashMap::new())),
            active_master_builds: Arc::new(Mutex::new(HashMap::new())),
            #[cfg(all(feature = "render", feature = "solver"))]
            active_stacks: Arc::new(Mutex::new(HashMap::new())),
            #[cfg(all(feature = "render", feature = "solver"))]
            dso_catalog: Arc::new(RwLock::new(None)),
            image_pool: Arc::new(
                rayon::ThreadPoolBuilder::new()
                    .num_threads(1)
                    .build()
                    .unwrap(),
            ),
            operation_queue: OperationQueue::start(),
            compute_queue: ComputeQueue::new(),
            iroh_node: std::sync::Arc::new(tokio::sync::Mutex::new(None)),
            zip_cache: std::sync::Arc::new(crate::zip_store::cache::ZipCache::for_tests()),
            apply_running: Default::default(),
        };

        clear_sync_caches(&ctx).unwrap();

        let conn = db(&ctx).unwrap().conn();
        assert_eq!(
            crate::db::get_setting(&conn, keys::SYNC_CACHED_PEER).unwrap(),
            None,
            "the cached peer setting must be gone"
        );
        assert_eq!(
            crate::db::get_setting(&conn, keys::SYNC_CACHED_RELAYS).unwrap(),
            None,
            "the cached relay map setting must be gone"
        );
    }
}

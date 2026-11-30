//! The outbound presentation state (Transfers Status Model v2 §D5): the one mapper from a raw
//! [`OutboundState`] plus the retry deadline, the recorded failure class and the receiver-busy
//! signal to the label the Transfers UI shows. The send engine and the status poll both read it,
//! so it lives beside the history rows ([`super::models`]) and not in the status snapshot module,
//! which re-exports it at its old path.

use chrono::{DateTime, Utc};

use super::models::OutboundState;

/// The machine-readable class prefixes a failed dial writes into `last_error`
/// (`sync::diagnostics::ConnectClass::tag`) that mean "the peer is not there"
/// (D1 §3.3). Kept in step with the engine's own set by
/// `absent_prefixes_match_the_engine_classes` — they are the same fact spelled
/// twice, on opposite sides of the store.
const PEER_ABSENT_PREFIXES: [&str; 4] = [
    "no_route:",
    "timeout:",
    "relay_unreachable:",
    "not_started:",
];

/// Whether this row's recorded failure says the PEER is absent, as opposed to
/// refusing us or our own side being broken.
pub fn peer_looks_absent(last_error: Option<&str>) -> bool {
    last_error.is_some_and(|e| PEER_ABSENT_PREFIXES.iter().any(|p| e.starts_with(p)))
}

/// The outbound presentation state (§D5), derived from the raw
/// [`OutboundState`], the armed-retry deadline, the recorded failure class, and
/// whether the destination peer is busy pulling a SIBLING batch of ours right now.
///
/// Precedence, non-terminal rows only:
///
/// 1. **`waiting_peer`** (D1) wins first: a package parked because its peer is
///    absent is waiting for a SIGNAL, not for an instant, so rendering a countdown
///    would put a number on the screen that means nothing — the transfer resumes
///    the moment the peer announces itself, which may be seconds or hours from now.
///    It also beats `receiver_busy`, which is the weaker (and possibly stale) fact:
///    "queued at the receiver" claims the receiver is alive and working, and a
///    peer-absent dial says it is not.
/// 2. **`queued_at_receiver`** (variant A) when `receiver_busy`: the receiver runs
///    ONE transfer per peer at a time, so a second batch's announce succeeds (it
///    lands in the peer's lane queue) and then sits there — durable state cannot
///    tell that apart from trouble, since both batches read `Transferring`. Without
///    this the row hits the 30s ack timeout, arms `next_retry_at`, and renders
///    "waiting · retry in N" — a countdown that reads like connectivity failure
///    while the receiver is in fact actively pulling our other batch.
/// 3. **`waiting`** (a live backoff window — neutral, not an error) then wins over
///    the raw state when `next_retry_at` is set AND that deadline is still in the
///    future; an armed-but-past deadline falls through to the raw state.
///
/// `receiver_busy` means: a sibling package addressed to this row's peer is being
/// served BY US right now, and this row is not that package (the api layer enforces
/// the "not that package" half — see `athenaeum_core::api::sync::row_receiver_busy`). It is
/// a live, decaying signal: once the peer stops pulling it goes false and the
/// ack-timeout ladder takes over exactly as it does today.
///
/// Which raw states it may relabel, and why:
/// - `Transferring` — **yes**, the classic case: announced, in the peer's lane,
///   waiting its turn behind a sibling.
/// - `Announced` — **yes**: the announce is out and the peer has it; the reason no
///   pull has started is the same serial lane.
/// - `Queued` — **no**: nothing has been announced yet, so the receiver has never
///   heard of this batch and cannot be queueing it. The queue is ours, and plain
///   `queued` already says so.
/// - `Delivered` — **no**: the bytes are fully uploaded and we are awaiting the
///   confirmation. `uploaded` is strictly more informative than "queued", and the
///   receiver being busy elsewhere doesn't change what has already left.
/// - terminal states — **no**, like every other non-raw label here.
pub fn outbound_display_state(
    state: OutboundState,
    next_retry_at: Option<&str>,
    last_error: Option<&str>,
    receiver_busy: bool,
    now: DateTime<Utc>,
) -> String {
    if !state.is_terminal() {
        if peer_looks_absent(last_error) {
            return "waiting_peer".to_string();
        }
        if receiver_busy
            && matches!(
                state,
                OutboundState::Announced | OutboundState::Transferring
            )
        {
            return "queued_at_receiver".to_string();
        }
        if let Some(ts) = next_retry_at {
            if let Ok(deadline) = DateTime::parse_from_rfc3339(ts) {
                if deadline.with_timezone(&Utc) > now {
                    return "waiting".to_string();
                }
            }
        }
    }
    match state {
        // Transfer-prepare spec §3: `preparing` names the REAL pre-announce
        // stage now (the worker is copying + hashing the payload), so an
        // announced package — whose bytes are staged and offered — says
        // `announced` instead of borrowing that label.
        OutboundState::Preparing => "preparing",
        OutboundState::Queued => "queued",
        OutboundState::Announced => "announced",
        OutboundState::Transferring => "transferring",
        OutboundState::Delivered => "uploaded",
        OutboundState::Confirmed => "confirmed",
        OutboundState::Failed => "failed",
        OutboundState::Cancelled => "cancelled",
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    /// RFC3339 stamp `secs` from `base` (positive = future, negative = past),
    /// formatted exactly like the engine's `next_retry_at`.
    fn offset(base: DateTime<Utc>, secs: i64) -> String {
        (base + Duration::seconds(secs)).to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
    }

    /// D1: a package parked because its peer is absent reads as `waiting_peer` and
    /// carries NO countdown — it resumes on a signal, and a number would be a lie.
    #[test]
    fn a_peer_absent_row_reads_as_waiting_for_the_peer() {
        let now = Utc::now();
        let future = (now + chrono::Duration::seconds(120)).to_rfc3339();
        for err in [
            "no_route: no known addresses",
            "timeout: dial timed out",
            "relay_unreachable: relay leg failed",
            "not_started: peer not started",
        ] {
            assert_eq!(
                outbound_display_state(OutboundState::Queued, None, Some(err), false, now),
                "waiting_peer",
                "{err}"
            );
            // Even with a countdown persisted (the probing head has one), the peer
            // fact wins: the row says who it is waiting for, not when it will try.
            assert_eq!(
                outbound_display_state(
                    OutboundState::Announced,
                    Some(&future),
                    Some(err),
                    false,
                    now
                ),
                "waiting_peer",
                "{err}"
            );
        }
    }

    /// Variant A, the whole point: a second batch to a receiver that is busy pulling
    /// a SIBLING says so, instead of counting down a retry the user reads as trouble.
    /// The countdown is armed (the ack timed out — the receiver's lane is serial and
    /// this batch is behind another), and `queued_at_receiver` beats it.
    #[test]
    fn queued_at_receiver_wins_over_the_countdown_when_a_sibling_is_served() {
        let now = Utc::now();
        let future = offset(now, 90);
        for state in [OutboundState::Announced, OutboundState::Transferring] {
            assert_eq!(
                outbound_display_state(state, Some(&future), None, true, now),
                "queued_at_receiver",
                "{state:?} behind a served sibling must not read as a countdown"
            );
            // With no retry armed at all it is still the honest label.
            assert_eq!(
                outbound_display_state(state, None, None, true, now),
                "queued_at_receiver",
                "{state:?}"
            );
        }
    }

    /// Honest-labeling guard: the package the receiver is ACTUALLY pulling is never
    /// the one queued behind something. The api layer encodes that by passing
    /// `receiver_busy = false` for the active row (see
    /// `athenaeum_core::api::sync::row_receiver_busy`); here we pin the pure half — the same
    /// row reads as its raw/waiting self the moment the flag is off.
    #[test]
    fn the_actively_served_package_never_reads_queued() {
        let now = Utc::now();
        let future = offset(now, 90);
        assert_eq!(
            outbound_display_state(OutboundState::Transferring, None, None, false, now),
            "transferring",
            "the moving package reads as moving"
        );
        assert_eq!(
            outbound_display_state(OutboundState::Transferring, Some(&future), None, false, now),
            "waiting",
            "and with a retry armed it keeps today's countdown exactly"
        );
    }

    /// A stale busy signal must never overwrite the stronger fact that the peer is
    /// gone: "queued at the receiver" claims the receiver is alive and working, and
    /// a peer-absent dial says it is not.
    #[test]
    fn peer_absent_beats_receiver_busy() {
        let now = Utc::now();
        assert_eq!(
            outbound_display_state(
                OutboundState::Transferring,
                None,
                Some("no_route: no known addresses"),
                true,
                now
            ),
            "waiting_peer"
        );
    }

    /// The label describes a queue at the RECEIVER, so it only applies to a batch we
    /// have actually announced and not yet finished uploading. `Queued` is our own
    /// local queue (nothing announced — the receiver has never heard of it) and
    /// `Delivered` means the bytes are fully uploaded ("uploaded — awaiting
    /// confirmation" is strictly more informative than "queued"). Neither is
    /// relabeled, busy sibling or not.
    #[test]
    fn local_queue_and_uploaded_states_are_not_relabeled() {
        let now = Utc::now();
        assert_eq!(
            outbound_display_state(OutboundState::Queued, None, None, true, now),
            "queued",
            "not announced yet — the receiver has nothing of ours to queue"
        );
        assert_eq!(
            outbound_display_state(OutboundState::Delivered, None, None, true, now),
            "uploaded",
            "bytes are up; 'uploaded' says more than 'queued'"
        );
        // Terminal rows are untouched by the flag as well.
        for state in [
            OutboundState::Confirmed,
            OutboundState::Failed,
            OutboundState::Cancelled,
        ] {
            let s = outbound_display_state(state, None, None, true, now);
            assert_ne!(s, "queued_at_receiver", "{state:?} is terminal");
        }
    }

    /// A peer that is UP and refusing us, or a failure we could not classify, is a
    /// different fact — those keep the ordinary schedule and its countdown.
    #[test]
    fn a_refusing_or_unclassified_failure_is_not_peer_absent() {
        let now = Utc::now();
        let future = (now + chrono::Duration::seconds(60)).to_rfc3339();
        assert_eq!(
            outbound_display_state(
                OutboundState::Queued,
                Some(&future),
                Some("refused: not on the peer's allow-list"),
                false,
                now
            ),
            "waiting"
        );
        assert_eq!(
            outbound_display_state(
                OutboundState::Queued,
                Some(&future),
                Some("other: disk full"),
                false,
                now
            ),
            "waiting"
        );
    }

    /// A TERMINAL row never reads as waiting for anyone, whatever stale reason it
    /// still carries.
    #[test]
    fn a_terminal_row_ignores_a_stale_absent_reason() {
        let now = Utc::now();
        for state in [
            OutboundState::Failed,
            OutboundState::Cancelled,
            OutboundState::Confirmed,
        ] {
            let s = outbound_display_state(state, None, Some("no_route: gone"), false, now);
            assert_ne!(s, "waiting_peer", "{state:?} is terminal");
        }
    }

    /// Drift guard: the prefixes this mapper treats as "peer absent" must be
    /// exactly the classes the ENGINE schedules flat. They are the same fact on
    /// opposite sides of the store, and nothing but this test ties them together.
    #[test]
    fn absent_prefixes_match_the_engine_classes() {
        use crate::diagnostics::ConnectClass;
        for class in [
            ConnectClass::NoRoute,
            ConnectClass::Timeout,
            ConnectClass::RelayUnreachable,
            ConnectClass::NotStarted,
        ] {
            let rendered = format!("{}: something", class.tag());
            assert!(
                peer_looks_absent(Some(&rendered)),
                "{} is flat-scheduled by the engine but not treated as absent here",
                class.tag()
            );
        }
        for class in [ConnectClass::Refused, ConnectClass::Other] {
            let rendered = format!("{}: something", class.tag());
            assert!(
                !peer_looks_absent(Some(&rendered)),
                "{} escalates in the engine and must not read as absent",
                class.tag()
            );
        }
    }

    #[test]
    fn outbound_display_state_maps_every_raw_state_without_retry() {
        let now = Utc::now();
        let cases = [
            (OutboundState::Queued, "queued"),
            // Transfer-prepare spec §3: `preparing` is now the REAL staging
            // stage; an announced row has left the building and says so.
            (OutboundState::Preparing, "preparing"),
            (OutboundState::Announced, "announced"),
            (OutboundState::Transferring, "transferring"),
            (OutboundState::Delivered, "uploaded"),
            (OutboundState::Confirmed, "confirmed"),
            (OutboundState::Failed, "failed"),
            (OutboundState::Cancelled, "cancelled"),
        ];
        for (state, expected) in cases {
            assert_eq!(
                outbound_display_state(state, None, None, false, now),
                expected,
                "{state:?}"
            );
        }
    }

    #[test]
    fn armed_future_retry_wins_over_raw_state_for_non_terminal() {
        let now = Utc::now();
        let future = offset(now, 30);
        // Every non-terminal raw state → waiting when a future retry is armed.
        for state in [
            OutboundState::Queued,
            OutboundState::Announced,
            OutboundState::Transferring,
            OutboundState::Delivered,
        ] {
            assert_eq!(
                outbound_display_state(state, Some(&future), None, false, now),
                "waiting",
                "{state:?} with a future retry should be waiting"
            );
        }
    }

    #[test]
    fn armed_past_retry_does_not_win() {
        let now = Utc::now();
        let past = offset(now, -30);
        assert_eq!(
            outbound_display_state(OutboundState::Transferring, Some(&past), None, false, now),
            "transferring"
        );
        assert_eq!(
            outbound_display_state(OutboundState::Announced, Some(&past), None, false, now),
            "announced"
        );
    }

    #[test]
    fn terminal_states_never_show_waiting_even_if_armed() {
        let now = Utc::now();
        let future = offset(now, 30);
        // A terminal row never shows waiting, even if a stale next_retry_at lingers.
        assert_eq!(
            outbound_display_state(OutboundState::Confirmed, Some(&future), None, false, now),
            "confirmed"
        );
        assert_eq!(
            outbound_display_state(OutboundState::Failed, Some(&future), None, false, now),
            "failed"
        );
        assert_eq!(
            outbound_display_state(OutboundState::Cancelled, Some(&future), None, false, now),
            "cancelled"
        );
    }

    #[test]
    fn unparseable_retry_deadline_falls_through_to_raw_state() {
        let now = Utc::now();
        assert_eq!(
            outbound_display_state(
                OutboundState::Transferring,
                Some("not-a-date"),
                None,
                false,
                now
            ),
            "transferring"
        );
    }
}

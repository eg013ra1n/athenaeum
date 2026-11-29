import { useCallback, useEffect, useRef, useState } from 'react';
import { ChevronDown, Copy, Check, FolderOpen, Loader2, SquareStack, Trash2 } from 'lucide-react';
import { api } from '../../api';
import { revealItemInDir } from '../../api/desktop';
import { isTauri } from '../../utils/platform';
import { useNotifications } from '../../contexts/NotificationContext';
import { useStackingContext } from '../../contexts/StackingContext';
import { useMasterPreview } from '../../hooks/useStackingRuns';
import { ConfirmDialog } from '../ConfirmDialog';
import { formatTimestamp } from '../../utils/dateFormatting';
import type {
  GroupStats,
  StackingRunDetail,
  StackingRunGroupRow,
  StackingRunSummary,
  SummaryGroup,
  WorkUsage,
} from '../../types/stacking';
import { readSelectedRunId, readShownFinishedRunId, writeSelectedRunId, writeShownFinishedRunId } from './stackingPrefs';
import { subjectKey, type StackSubject } from './subject';
import { useStackingSubjectApi } from './useStackingSubjectApi';
import { ProvenanceModal } from './ProvenanceModal';
import { formatBytes } from './formatBytes';
import { snrGainLabel } from './snrGain';

function basename(path: string): string {
  const parts = path.split(/[\\/]/);
  return parts[parts.length - 1] || path;
}

/** Type guard for a parsed `GroupStats` (fix round 1, Important #7) —
 *  checks exactly the fields the card below reads, so a shape that doesn't
 *  actually support those reads is rejected here rather than trusted via
 *  `as GroupStats` and blowing up (or silently rendering `undefined`) at
 *  render time.
 *
 *  `lnFrames` (final fix wave, A6) is checked as OPTIONAL, not required: a
 *  `stats_json` row written by a pre-M2 run has no `lnFrames` key at all
 *  (the field didn't exist yet), and that legacy shape must still pass —
 *  rejecting it outright would hide every OTHER stat the card renders, not
 *  just the LN line. `undefined` is accepted; a present-but-wrong-typed
 *  value is not. The render below (`LN: …`) still has to read this
 *  defensively, since the generated `GroupStats` type itself declares
 *  `lnFrames: number` (never optional) for every CURRENT run. */
function isGroupStats(x: unknown): x is GroupStats {
  if (!x || typeof x !== 'object') return false;
  const o = x as Record<string, unknown>;
  return (
    typeof o.rejectedLowFraction === 'number' &&
    typeof o.rejectedHighFraction === 'number' &&
    Array.isArray(o.masterNoise) &&
    Array.isArray(o.snrGain) &&
    (o.lnFrames === undefined || typeof o.lnFrames === 'number')
  );
}

function parseGroupStats(raw: string | null): GroupStats | null {
  if (!raw) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch (err) {
    console.error('[ResultsPanel] failed to parse group stats_json:', err);
    return null;
  }
  if (!isGroupStats(parsed)) {
    console.error('[ResultsPanel] group stats_json failed shape validation:', parsed);
    return null;
  }
  return parsed;
}

/** Reveal on desktop (`revealItemInDir` — a no-op on the web build); on the
 *  web build show the full path with a copy-to-clipboard button instead,
 *  branching on the exact `isTauri` check `src/api/desktop.ts` itself
 *  documents. Fix round 1, Minor #5: `revealItemInDir` (opens the item's
 *  PARENT folder and highlights it), not `openPath` (opens the file/folder
 *  itself) — the same function every other "reveal in file manager" call
 *  site in the app already uses (`RoleInspector.tsx`,
 *  `DualPaneFileBrowser.tsx`, `MonitoredInspector.tsx`,
 *  `ArchiveInspector.tsx`). */
function RevealOrPath({ path }: { path: string | null }) {
  const [copied, setCopied] = useState(false);
  const [copyFailed, setCopyFailed] = useState(false);

  if (!path) return <span className="text-xs text-content-muted">no master file yet</span>;

  if (isTauri) {
    return (
      <button
        type="button"
        onClick={() => void revealItemInDir(path).catch((e) => console.error('[ResultsPanel] revealItemInDir failed:', e))}
        className="flex items-center gap-1 text-xs text-content-secondary hover:text-accent transition-colors"
      >
        <FolderOpen size={12} /> Reveal
      </button>
    );
  }

  const handleCopy = async () => {
    setCopyFailed(false);
    let ok = false;
    try {
      // Same "require the real method, never claim success without
      // actually copying" discipline as `SyncSection.tsx`'s ticket copy.
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(path);
        ok = true;
      } else if (typeof document !== 'undefined' && document.execCommand) {
        const ta = document.createElement('textarea');
        ta.value = path;
        ta.style.position = 'fixed';
        ta.style.opacity = '0';
        document.body.appendChild(ta);
        ta.select();
        ok = document.execCommand('copy');
        document.body.removeChild(ta);
      }
    } catch (err) {
      console.error('[ResultsPanel] copy path failed:', err);
    }
    if (ok) {
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } else {
      console.error('[ResultsPanel] copy path failed: clipboard unavailable');
      setCopyFailed(true);
      setTimeout(() => setCopyFailed(false), 2000);
    }
  };

  return (
    <div className="flex items-center gap-1.5 text-xs min-w-0">
      <span className="font-mono text-content-muted truncate" title={path}>{path}</span>
      <button
        type="button"
        onClick={() => void handleCopy()}
        title={copyFailed ? 'Copy failed — select the path and copy manually' : 'Copy path'}
        className="shrink-0 p-0.5 rounded hover:text-accent transition-colors text-content-muted"
      >
        {copyFailed ? <span className="text-error">!</span> : copied ? <Check size={12} /> : <Copy size={12} />}
      </button>
    </div>
  );
}

/** M3 Task 6: the same "run's finished `summary`, not the progressively-
 *  updated `StackingRunGroupRow`" split as `lnReferencePath` below —
 *  `weightMapPath` and the drizzle stats (`DrizzleStats`, per-plane FWHM/
 *  coverage) live only on `SummaryGroup`, written once at Output. The gate
 *  for whether drizzle ran at all is `group.drizzlePath` (the DB row,
 *  present even before/without a loaded summary), not this slice's own
 *  `drizzlePath` — see the render below. Wave 6c Task 8 (D4): the two
 *  coverage maps' paths come the same way. */
type GroupSummary = Pick<
  SummaryGroup,
  'drizzlePath' | 'weightMapPath' | 'drizzle' | 'coveragePath' | 'drizzleCoveragePath'
>;

const COVERAGE_CAPTION = 'Coverage map — frames per pixel';

/** The actual preview render for one written master light (M4d Task 3,
 *  ruling R-M4d-5) — 160 px tall, `object-contain` so a wide master is
 *  never cropped, on a `bg-surface-elevated` ground that IS the loading
 *  state (no spinner for a thumbnail). A failed render says so in one
 *  muted line rather than leaving a blank box: the usual cause is a master
 *  that has been moved or archived since the run, which the user can act
 *  on — `truncate` (M4d final review nit) keeps a long backend message on
 *  one line, the full text still reachable via `title`.
 *
 *  Pure/presentational — no fetch of its own — so `MasterCard` can call
 *  [`useMasterPreview`] directly for each thumbnail (it needs every one's
 *  state to sequence the next). `loading="lazy"` was dropped (M4d final
 *  review nit): the `src` is always a same-page blob URL the hook already
 *  fetched eagerly, so the attribute deferred nothing. */
function ThumbnailBox({ url, error, label }: { url: string | null; error: string | null; label: string }) {
  if (error) {
    return (
      <p className="text-[10px] text-content-muted truncate" title={error}>
        No preview — {error}
      </p>
    );
  }

  return (
    <div className="h-40 w-full rounded bg-surface-elevated border border-border/40 overflow-hidden">
      {url && <img src={url} alt={`Preview of ${label}`} className="h-full w-full object-contain" />}
    </div>
  );
}

/** `SummaryGroup.lnReferencePath` lives on the run's finished `summary`, not
 *  on the `StackingRunGroupRow` this card is built from (that row updates
 *  progressively while the run is still in flight; the LN reference path is
 *  written once, at Output) — the caller matches it in by `groupKey` and
 *  hands it down here rather than this card reaching into `summary` itself. */
function MasterCard({
  group,
  lnReferencePath,
  groupReferenceFrameId,
  groupSummary,
  drizzleConfigEnabled,
}: {
  group: StackingRunGroupRow;
  lnReferencePath: string | null;
  /** M4b (ruling R-M4b-4): this group's OWN registration reference, shown
   *  only when the run was in native geometry mode — in co-registered mode
   *  it is the run reference the header already names, and repeating it per
   *  card would say nothing. `null` on a co-registered run, a run whose
   *  summary hasn't loaded, or a pre-M4b summary. */
  groupReferenceFrameId: number | null;
  /** `null` when the run's `summary` hasn't loaded yet (or this group has
   *  none in it) — the drizzle stats, the weight-map path and the coverage
   *  maps below are simply omitted in that case; `group.drizzlePath` alone
   *  still drives whether the "Drizzle" line renders at all. */
  groupSummary: GroupSummary | null;
  /** `runDetail.summary?.config.drizzle.enabled` — whether THIS run's own
   *  config had drizzle on, independent of the current draft config. Drives
   *  the "skipped" line when the run had it on but this group has no path. */
  drizzleConfigEnabled: boolean;
}) {
  const stats = parseGroupStats(group.statsJson);
  const snrGain = stats ? snrGainLabel(stats) : null;
  const dstats = groupSummary?.drizzle ?? null;
  const coveragePath = groupSummary?.coveragePath ?? null;

  // M4d final review, Important #1 part 3: fetch the master's own thumbnail
  // first, and hold the drizzle one back until it resolves — a group with
  // both previews used to fire two renders into the backend at once, each
  // reading the master light's full float buffer before downscaling.
  // `useMasterPreview` is called directly here because this card needs each
  // thumbnail's `url`/`error` to know when it has settled; passing `null`
  // args when there is no path is the hook's own "nothing to fetch" case,
  // so a `*Resolved` flag starts (and stays) `true` and the next fetch is
  // never blocked on an output this group never wrote. Wave 6c Task 8 (D4):
  // the coverage map's thumbnail is the third in the chain — after the
  // drizzle one when the group has it, else after the master's — so there
  // is still one render at a time.
  const master = useMasterPreview(
    group.masterPath ? group.runId : null,
    group.masterPath ? group.groupKey : null,
    'master',
  );
  const masterResolved = !group.masterPath || master.url !== null || master.error !== null;
  const drizzle = useMasterPreview(
    group.drizzlePath ? group.runId : null,
    group.drizzlePath ? group.groupKey : null,
    'drizzle',
    512,
    masterResolved,
  );
  const drizzleResolved = !group.drizzlePath || drizzle.url !== null || drizzle.error !== null;
  const coverage = useMasterPreview(
    coveragePath ? group.runId : null,
    coveragePath ? group.groupKey : null,
    'coverage',
    512,
    masterResolved && drizzleResolved,
  );

  return (
    <div className="bg-surface rounded-lg border border-border p-3 space-y-2 min-w-0">
      <div className="flex items-start gap-2">
        <SquareStack size={28} className="text-content-muted shrink-0 mt-0.5" />
        <div className="min-w-0">
          <p className="text-sm font-medium text-content truncate" title={group.masterPath ?? group.groupKey}>
            {group.masterPath ? basename(group.masterPath) : group.groupKey}
          </p>
        </div>
      </div>

      {/* M4d Task 3 (ruling R-M4d-5): the master's own thumbnail, and the
       *  drizzled master's when the group has one. Gated on the PATH the
       *  group row records, so a group that never wrote the output asks for
       *  no preview at all (rather than fetching a guaranteed 404). */}
      {coveragePath != null ? (
        // D4: the coverage map's thumbnail sits beside the master's, labelled, its path line under it.
        <div data-testid="master-previews" className="grid grid-cols-2 gap-2 items-start">
          {group.masterPath && (
            <ThumbnailBox url={master.url} error={master.error} label={basename(group.masterPath)} />
          )}
          <figure className="min-w-0 space-y-1">
            <ThumbnailBox url={coverage.url} error={coverage.error} label={basename(coveragePath)} />
            <figcaption className="text-[11px] text-content-muted">{COVERAGE_CAPTION}</figcaption>
            <RevealOrPath path={coveragePath} />
          </figure>
        </div>
      ) : (
        group.masterPath && <ThumbnailBox url={master.url} error={master.error} label={basename(group.masterPath)} />
      )}
      {group.drizzlePath && (
        <ThumbnailBox url={drizzle.url} error={drizzle.error} label={basename(group.drizzlePath)} />
      )}

      <p className="text-xs text-content-secondary tabular-nums">
        {group.includedCount} frames
        {groupReferenceFrameId != null && ` · reference #${groupReferenceFrameId}`}
      </p>

      {/* Fix round 1, Important #7: omit the stats line entirely when
       *  `statsJson` is absent or fails shape validation — no "—"
       *  placeholders standing in for numbers that were never computed
       *  (a group whose stats stage hasn't run yet, or an imported/corrupt
       *  row) rather than a real zero. */}
      {stats && (
        <p className="text-xs text-content-secondary tabular-nums">
          {((stats.rejectedLowFraction + stats.rejectedHighFraction) * 100).toFixed(3)}% rejected
          {' · '}
          {stats.masterNoise.length > 0 ? `noise ${stats.masterNoise[0].toExponential(3)}` : 'noise —'}
          {' · '}
          <span title={snrGain?.title}>{snrGain?.text}</span>
          {/* M4c Task 3: only when the large-scale second pass actually
           *  ran — `null` means it was off, or it was asked for and could
           *  not run (the run's warnings say so), and a "0.000%" line
           *  would read as "it ran and found nothing". */}
          {typeof stats.largeScaleRejectedFraction === 'number' && (
            <>
              {' · '}
              {`large-scale ${(stats.largeScaleRejectedFraction * 100).toFixed(3)}% forced`}
            </>
          )}
        </p>
      )}

      {/* LN reference (M2 Task 8): `lnReferencePath` is `None` whenever local
       *  normalization didn't run for this group at all (disabled, the run
       *  never reached Output, or a ruling-R3 fallback to global
       *  normalization applied) — that single flag is the gate for the
       *  whole block, per the field's own doc in `types/stacking.ts`. */}
      {lnReferencePath != null && (
        <div className="pt-1 border-t border-border/40 space-y-1">
          <p className="text-xs text-content-secondary tabular-nums">
            {/* A6: `stats.lnFrames` is absent (not just falsy-zero) on a
             *  legacy pre-M2 `stats_json` row — render "—", never
             *  "undefined". */}
            LN: {typeof stats?.lnFrames === 'number' ? stats.lnFrames : '—'}/{group.includedCount} frames
          </p>
          <div className="flex items-center gap-1.5 text-xs text-content-muted">
            <span>LN reference:</span>
            <RevealOrPath path={lnReferencePath} />
          </div>
        </div>
      )}

      {/* Drizzle (M3 Task 6): gated on `group.drizzlePath` — the DB row,
       *  present as soon as the group's drizzle write lands, independent of
       *  whether the run `summary` (built once, at Output) has loaded yet. */}
      {group.drizzlePath != null ? (
        <div className="pt-1 border-t border-border/40 space-y-1">
          <div className="flex items-center gap-1.5 text-xs text-content-muted">
            <span>Drizzle {dstats?.scale ?? '?'}×:</span>
            <RevealOrPath path={group.drizzlePath} />
          </div>
          {dstats && (
            <p className="text-xs text-content-secondary tabular-nums">
              FWHM {dstats.fwhmPx.map((v) => v.toFixed(2)).join(' / ')} px
              {' · '}
              coverage {dstats.coverage.map((c) => `${(c * 100).toFixed(1)}%`).join(' / ')}
            </p>
          )}
          {groupSummary?.weightMapPath != null && (
            <div className="flex items-center gap-1.5 text-xs text-content-muted">
              <span>Weight map:</span>
              <RevealOrPath path={groupSummary.weightMapPath} />
            </div>
          )}
          {/* D4: a path line only — the drizzled map is not rendered. */}
          {groupSummary?.drizzleCoveragePath != null && (
            <div className="flex items-center gap-1.5 text-xs text-content-muted">
              <span>Drizzle coverage map:</span>
              <RevealOrPath path={groupSummary.drizzleCoveragePath} />
            </div>
          )}
        </div>
      ) : (
        drizzleConfigEnabled && (
          <p className="pt-1 border-t border-border/40 text-xs text-content-muted">
            Drizzle: skipped — see warnings
          </p>
        )
      )}

      {group.status === 'failed' && group.error && (
        <p className="text-xs text-error">{group.error}</p>
      )}
      {/* A skipped group ends with no master; its row says why (a run from an
       *  older build has no reason, so the bare word stands). */}
      {group.status === 'skipped' && (
        <p className="text-xs text-warning">
          {group.error ? `Skipped: ${group.error}` : 'Skipped'}
        </p>
      )}

      <RevealOrPath path={group.masterPath} />
    </div>
  );
}

/** `" · 2 of 5 groups without a master"` for a finished run that lost some
 *  groups (skipped or failed); empty otherwise. */
function withoutMasterLabel(r: StackingRunSummary): string {
  const without = r.groupCount - r.masterPaths.length;
  return r.run.status === 'done' && without > 0
    ? ` · ${without} of ${r.groupCount} group${r.groupCount === 1 ? '' : 's'} without a master`
    : '';
}

/** The command names a failure line reports, per subject kind (the adapter in
 *  `useStackingSubjectApi.ts` picks the command; these are only for the log). */
const COMMAND_NAMES = {
  frameSet: {
    runs: 'get_stacking_runs',
    usage: 'get_stacking_work_usage',
    cleanup: 'cleanup_stacking_work',
  },
  project: {
    runs: 'get_project_stacking_runs',
    usage: 'get_project_stacking_work_usage',
    cleanup: 'cleanup_project_stacking_work',
  },
} as const;

export interface ResultsPanelProps {
  /** What the panel lists runs for: a frame set or a project. */
  subject: StackSubject;
  /** True while a run is active for this subject (`StackingTab`'s own
   *  `isRunning(key) || plan?.activeRunId != null`, threaded through
   *  rather than recomputed here so the two never disagree on what
   *  "running" means). Gates the cleanup button. */
  running: boolean;
  /** Lifts the currently-selected run's detail up to `StackingTab` so the
   *  Frames table (a sibling, not a child, of this panel) can join its own
   *  rows against it. */
  onSelectedRunDetailChange: (detail: StackingRunDetail | null) => void;
}

/** The results panel (spec §11.2): run history dropdown, master cards per
 *  group, Provenance, and the working-folder usage/cleanup line. Owns its
 *  own runs/detail/usage fetching — the same self-contained-fetch pattern
 *  Task 3's `OutputPanel` used for `get_stacking_paths`. */
export function ResultsPanel({ subject, running, onSelectedRunDetailChange }: ResultsPanelProps) {
  const { notify } = useNotifications();
  const { lastOutcome } = useStackingContext();
  const subjectApi = useStackingSubjectApi(subject);
  const commandNames = COMMAND_NAMES[subject.kind];
  const noun = subject.kind === 'frameSet' ? 'set' : 'project';

  const [runs, setRuns] = useState<StackingRunSummary[] | null>(null);
  const [runsError, setRunsError] = useState<string | null>(null);
  const [selectedRunId, setSelectedRunId] = useState<number | null>(null);
  const [runDetail, setRunDetail] = useState<StackingRunDetail | null>(null);
  const [usage, setUsage] = useState<WorkUsage | null>(null);
  const [usageError, setUsageError] = useState<string | null>(null);
  const [provenanceOpen, setProvenanceOpen] = useState(false);
  const [confirmCleanupOpen, setConfirmCleanupOpen] = useState(false);
  const [cleaning, setCleaning] = useState(false);

  const stackKey = subjectKey(subject);
  const lastOutcomeRunId = lastOutcome.get(stackKey)?.runId;
  // Read by `fetchRuns` without making it a dependency: its own effect already re-runs on a new outcome.
  const lastOutcomeRunIdRef = useRef(lastOutcomeRunId);
  lastOutcomeRunIdRef.current = lastOutcomeRunId;

  const runsSeqRef = useRef(0);
  const fetchRuns = useCallback(async () => {
    const seq = ++runsSeqRef.current;
    try {
      const list = await subjectApi.getRuns(20);
      if (seq !== runsSeqRef.current) return; // superseded by a later call
      setRuns(list);
      setRunsError(null);
      // A run of this subject that finished since the panel last switched to one takes the selection once: the run
      // the user just started is the one to see. After that, the user's own choice stands.
      const finished = lastOutcomeRunIdRef.current;
      if (finished != null && finished !== readShownFinishedRunId(stackKey) && list.some((r) => r.run.id === finished)) {
        writeShownFinishedRunId(stackKey, finished);
        setSelectedRunId(finished);
        return;
      }
      setSelectedRunId((prev) => {
        if (prev != null && list.some((r) => r.run.id === prev)) return prev;
        const remembered = readSelectedRunId(stackKey);
        if (remembered != null && list.some((r) => r.run.id === remembered)) return remembered;
        return list.length > 0 ? list[0].run.id : null; // newest first
      });
    } catch (err) {
      console.error(`[ResultsPanel] ${commandNames.runs} failed:`, err);
      if (seq === runsSeqRef.current) setRunsError(String(err));
    }
  }, [subjectApi, stackKey, commandNames]);

  // Mount / subject change, every completion of a run for this subject, and any
  // catalog change a completed run (or something else) might have caused.
  useEffect(() => { void fetchRuns(); }, [fetchRuns, lastOutcomeRunId]);
  useEffect(() => {
    const handler = () => { void fetchRuns(); };
    window.addEventListener('library-updated', handler);
    return () => window.removeEventListener('library-updated', handler);
  }, [fetchRuns]);

  // The selected run's detail — re-fetched on selection AND whenever this
  // subject gets a fresh outcome (the previously-selected run might be the one
  // that just finished, its `summary` now populated for the first time).
  const detailSeqRef = useRef(0);
  useEffect(() => {
    if (selectedRunId == null) {
      setRunDetail(null);
      return;
    }
    writeSelectedRunId(stackKey, selectedRunId);
    let cancelled = false;
    const seq = ++detailSeqRef.current;
    (async () => {
      try {
        const detail = await api.invoke<StackingRunDetail>('get_stacking_run', { runId: selectedRunId });
        if (cancelled || seq !== detailSeqRef.current) return;
        setRunDetail(detail);
      } catch (err) {
        console.error('[ResultsPanel] get_stacking_run failed:', err);
        if (!cancelled && seq === detailSeqRef.current) setRunDetail(null);
      }
    })();
    return () => { cancelled = true; };
  }, [selectedRunId, stackKey, lastOutcomeRunId]);

  useEffect(() => {
    onSelectedRunDetailChange(runDetail);
  }, [runDetail, onSelectedRunDetailChange]);

  const fetchUsage = useCallback(async () => {
    try {
      const u = await subjectApi.getWorkUsage();
      setUsage(u);
      setUsageError(null);
    } catch (err) {
      console.error(`[ResultsPanel] ${commandNames.usage} failed:`, err);
      // Fix round 1, Minor #6: a fetch failure must not leave the line
      // reading "loading…" forever — that's indistinguishable from a slow
      // request still in flight.
      setUsageError(String(err));
    }
  }, [subjectApi, commandNames]);
  useEffect(() => { void fetchUsage(); }, [fetchUsage, lastOutcomeRunId]);

  const handleCleanup = useCallback(async () => {
    setCleaning(true);
    try {
      const freed = await subjectApi.cleanup('intermediates');
      notify({
        title: 'Stacking intermediates deleted',
        detail: `Freed ${formatBytes(freed)}`,
        kind: 'stacking',
        tone: 'success',
      });
      // Fix round 1, Important #1: `cleanup_stacking_work` deletes the
      // artifact rows `build_plan` derives `calibratedCached`/
      // `metricsCached`/`staleStages` from — without this, the board keeps
      // showing them as cached and "Re-run from" keeps offering stale
      // stages after a successful cleanup. `StackingTab` already listens
      // for this event (the same one a finished master build or another
      // completed run dispatches).
      window.dispatchEvent(new Event('library-updated'));
      await fetchUsage();
    } catch (err) {
      console.error(`[ResultsPanel] ${commandNames.cleanup} failed:`, err);
      notify({
        title: 'Could not delete intermediates',
        detail: String(err),
        kind: 'stacking',
        tone: 'warning',
        hasErrors: true,
      });
    } finally {
      setCleaning(false);
      setConfirmCleanupOpen(false);
    }
  }, [subjectApi, commandNames, notify, fetchUsage]);

  const selectedRun = runs?.find((r) => r.run.id === selectedRunId) ?? null;
  const skippedCount = runDetail?.groups.filter((g) => g.status === 'skipped').length ?? 0;
  // Brief's literal gate: disabled only while a run is active for this subject
  // (the backend's own `Conflict` refusal is the same condition, checked
  // again server-side — see the catch below).
  const cleanupDisabled = running || cleaning;

  return (
    <div className="bg-surface-elevated rounded-lg p-3 space-y-3">
      <div className="flex items-center justify-between gap-2 flex-wrap">
        <h4 className="text-sm font-medium text-content">Results</h4>

        {runs && runs.length > 0 && (
          <div className="relative">
            <select
              value={selectedRunId ?? ''}
              onChange={(e) => setSelectedRunId(Number(e.target.value))}
              className="appearance-none pr-7 pl-2 py-1 text-xs bg-surface border border-border rounded text-content-secondary focus:outline-none focus:ring-1 focus:ring-accent"
            >
              {runs.map((r) => (
                <option key={r.run.id} value={r.run.id}>
                  {`#${r.run.id} · ${formatTimestamp(r.run.startedAt)} · ${r.run.status}${withoutMasterLabel(r)}`}
                </option>
              ))}
            </select>
            <ChevronDown size={12} className="pointer-events-none absolute right-2 top-1/2 -translate-y-1/2 text-content-muted" />
          </div>
        )}
      </div>

      {runsError && <p className="text-sm text-error">Failed to load run history: {runsError}</p>}

      {runs == null && !runsError && (
        <div className="flex items-center gap-2 text-sm text-content-muted py-4">
          <Loader2 size={14} className="animate-spin" /> Loading run history…
        </div>
      )}

      {runs != null && runs.length === 0 && (
        <p className="text-sm text-content-muted py-2">No runs yet.</p>
      )}

      {selectedRun && runDetail && (
        <>
          <div className="flex items-center justify-between gap-2">
            <p className="text-xs text-content-muted">
              {runDetail.groups.length} group{runDetail.groups.length === 1 ? '' : 's'}
              {skippedCount > 0 && <span className="text-warning"> · {skippedCount} skipped</span>}
              {runDetail.run.error ? ` · ${runDetail.run.error}` : ''}
              {/* The run's resolved reference, and — when stage 5's
               *  two-pass pick moved it (M4a Task 4, ruling R-M4a-5) — the
               *  frame stage 4 had originally chosen. `switchedFrom` is
               *  null on every run that kept its first pick. */}
              {runDetail.summary?.reference.filename && (
                <>
                  {' · reference '}
                  <span className="font-mono" title={runDetail.summary.reference.filename}>
                    {runDetail.summary.reference.filename}
                  </span>
                  {runDetail.summary.reference.switchedFrom != null &&
                    ` · switched from #${runDetail.summary.reference.switchedFrom} (two-pass)`}
                </>
              )}
            </p>
            <button
              type="button"
              onClick={() => setProvenanceOpen(true)}
              disabled={!runDetail.summary}
              title={runDetail.summary ? undefined : 'Provenance is available once the run finishes'}
              className={`text-xs font-medium transition-colors ${
                runDetail.summary
                  ? 'text-accent hover:text-accent-hover'
                  : 'text-content-muted cursor-not-allowed'
              }`}
            >
              Provenance
            </button>
          </div>

          {runDetail.groups.length > 0 ? (
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-2">
              {runDetail.groups.map((g) => {
                const sg = runDetail.summary?.groups.find((s) => s.key === g.groupKey) ?? null;
                return (
                  <MasterCard
                    key={g.id}
                    group={g}
                    lnReferencePath={sg?.lnReferencePath ?? null}
                    groupReferenceFrameId={
                      runDetail.summary?.config.registration.geometry === 'native'
                        ? (sg?.referenceFrameId ?? null)
                        : null
                    }
                    groupSummary={
                      sg
                        ? {
                            drizzlePath: sg.drizzlePath,
                            weightMapPath: sg.weightMapPath,
                            drizzle: sg.drizzle,
                            coveragePath: sg.coveragePath,
                            drizzleCoveragePath: sg.drizzleCoveragePath,
                          }
                        : null
                    }
                    drizzleConfigEnabled={runDetail.summary?.config.drizzle.enabled ?? false}
                  />
                );
              })}
            </div>
          ) : (
            <p className="text-sm text-content-muted">This run has no groups yet.</p>
          )}
        </>
      )}

      {/* Working-folder usage */}
      <div className="pt-2 border-t border-border/60 flex items-center justify-between gap-3 flex-wrap">
        <p className="text-xs text-content-muted">
          {usage
            ? `Working folder: ${formatBytes(usage.totalBytes)} total — ${formatBytes(usage.calibratedBytes)} calibrated · ${formatBytes(usage.registeredBytes)} registered · ${formatBytes(usage.lnBytes)} local-norm · ${formatBytes(usage.runsBytes)} run archives · ${formatBytes(usage.rejBytes)} rejection bitmaps · ${formatBytes(usage.previewsBytes)} previews`
            : usageError
              ? 'Working folder usage: unavailable'
              : 'Working folder usage: loading…'}
        </p>
        <button
          type="button"
          onClick={() => setConfirmCleanupOpen(true)}
          disabled={cleanupDisabled}
          title={running ? `A run is active for this ${noun}` : undefined}
          className={`flex items-center gap-1.5 px-2.5 py-1 rounded text-xs font-medium border transition-colors ${
            cleanupDisabled
              ? 'border-border text-content-muted cursor-not-allowed'
              : 'border-border text-content-secondary hover:bg-surface-hover'
          }`}
        >
          <Trash2 size={12} />
          Delete intermediates
        </button>
      </div>

      {provenanceOpen && runDetail?.summary && (
        <ProvenanceModal summary={runDetail.summary} onClose={() => setProvenanceOpen(false)} />
      )}

      <ConfirmDialog
        isOpen={confirmCleanupOpen}
        title="Delete stacking intermediates?"
        message={`Removes this ${noun}'s registered, calibrated and local-normalization working files — the reproducible stage output. Run manifests and master lights are kept. This cannot be undone.`}
        confirmText={cleaning ? 'Deleting…' : 'Delete intermediates'}
        confirmDanger
        onConfirm={() => { if (!cleaning) void handleCleanup(); }}
        onCancel={() => { if (!cleaning) setConfirmCleanupOpen(false); }}
      />
    </div>
  );
}

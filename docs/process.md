# How we work

The owner sets goals and priorities, makes the decisions, and approves anything that leaves the dev machines or
changes a server: a push to `main` or GitHub, a release, a deploy. Agents do the rest, and the board shows the owner
where every task stands. Read this before taking a task. `CLAUDE.md` holds the code rules; the reference under
`docs/<subsystem>/` holds how each part works.

## Who does what

| Who | Does |
| ---- | ---- |
| Owner | Goals, the order of the queue, decisions, pushes to `main` and GitHub, releases, server changes |
| Claude Code | Author by default: takes a task, runs it to the end, dispatches subagents (skill `lean-execution`) |
| Codex | Independent reviewer, called by command (below); author of a task that touches no shared code (CI, tooling) when the owner assigns it |

Every task has one author and one reviewer, never the same agent. The dev Mac (16 GB) runs one implementer at a time,
so two authors work in parallel only on tasks that share no file.

## The tracker

GitLab issues of `root/athenaeum` on the home GitLab (`http://192.168.31.208:9080`).

- **A milestone is a job**: tasks that ship together, such as "starloom #4/#5". **An issue is a task**: one session
  of work, one reviewable change. A task too big for one session is split.
- **The board** has the lists Open (the queue, in priority order), `doing`, `review`, `waiting-owner` and Closed. An
  issue carries at most one of the three status labels.
- **`owed`** marks a check owed after a merge (a smoke on real data, a Windows run). The issue stays open until the
  check passes.
- New issues use the template **Task** (`.gitlab/issue_templates/Task.md`).
- `python3 -I scripts/dev/issue.py` reads and writes issues: `list`, `show N`, `new`, `comment N`, `state N`,
  `status N`, `milestone`, `setup` (its header lists the arguments). Every agent uses it rather than the raw API: it
  prints only what a task needs.

## A task, start to end

1. **Open.** An issue from the template. Its first lines say in plain words what changes for the user; **Done when**
   lists checks anyone can observe; **Inputs** name the reference sections and the design or plan section to read.
2. **Take.** A fresh session: "take #N". Read the issue (`issue.py show N --comments 3`) and what its Inputs name,
   nothing older: no ledgers, no whole plans, no closed issues. `issue.py status N doing`; fill Branch and Base.
3. **Work.** One subagent per phase (`lean-execution`). Run narrow tests while working; the checks table below says
   what runs before review.
4. **Review.** Commit, `issue.py status N review`, then run the reviewer from the task's checkout:

   ```sh
   codex exec review --base <base-sha> "Issue #N: <its Done when>. Blocking findings first, each with the place, a reproduction and the expected behaviour; then minor ones; 30 lines at most."
   ```

   Post the verdict as a comment. A blocking finding gets a fix commit; the reviewer then checks the fix and what it
   touches, not the whole task again. Review may run while the slow checks run.
5. **Close.** Update the subsystem reference (current truth) and its history entry. Post the closing comment, then
   `issue.py status N done`, or put `Closes #N` in the last commit. A push to `main` or GitHub waits for the owner's
   word; until then the task sits in `waiting-owner`.
6. **Blocked on the owner.** `issue.py status N waiting-owner`, the question as a comment with the recommended answer
   first, and in the chat a push notification and the question itself.

### The issue's text

- The **State** section of the description is one or two lines, replaced in place (`issue.py state N "…"`): what is
  happening now and the next step.
- **One comment per stage**, 15 lines at most. It starts with who wrote it and the result:

  ```text
  **Claude · Work: Analysis writes NULL for "no stars"** (`33a164ff..1a2b3c4`)
  - done: migration 31, model and TS types; old rows rewritten
  - proof: `cargo test -p athenaeum-core db::` → 212 passed; catalog copy reopened twice, same rows
  - next: review
  ```

- Logs, lab output, diffs and tables stay on disk or in CI and are cited by path. They are never pasted into an issue.

## Which checks

| Change | While working | Before review or close |
| ---- | ---- | ---- |
| Docs only | The paths and commands named exist | Read the final diff |
| UI | Affected Vitest, `npx tsc --noEmit` | The screen in the real app; an API change also checks both hosts and `ts_contract` |
| Rust | The changed crate's tests for the behaviour | A large change: push `test/<name>` (Linux + Windows) on the final commit |
| Schema, sync, file formats | A catalog copy, error and rollback paths, old readers | The migration run twice, integrity, the wire's golden pins; a network change on two clients |
| Numerics | A real FITS/XISF, a short lab run | The full group at master level (stacking), bars fixed before the run |

One full run on a commit serves the author and the reviewer alike; whoever the issue names runs it. A new commit does
not inherit an old one's green. A result names its commit, platform, command and data. Known flakes are compared by
name and cause, never by count.

## Machines

| Machine | Use |
| ---- | ---- |
| Dev Mac (16 GB) | Editing, Tauri, narrow tests; one heavy build at a time; agents build in `target-agent` |
| linrunner1, through GitLab | `test/<name>` branch: Linux and Windows on the pushed commit |
| EVO-X2 | `wintest/<name>` branch: Windows only |
| M4 Max | Long `athenaeum-lab` series on real data |

Outside code is read first and only then pushed as `test/pr-<number>`; unread code never runs on our machines.

## Documentation

| Layer | Holds | Rule |
| ---- | ---- | ---- |
| The issue | The live state of one task | Description edited in place; one short comment per stage |
| `docs/<subsystem>/README.md` | How the part works now, and its rules | At most about 40 KB; updated when a task closes; no dated story |
| `docs/<subsystem>/history.md` | Rulings and acceptance runs, by date | One entry per decision: date, decision, why, evidence path; opened only through a link |
| `docs/design/YYYY-MM-DD-<topic>.md` | A design a task needs before code | Two or three pages; named in the issue's Inputs; frozen once built |
| `docs/superpowers/` | Specs, plans, research and open items written until 2026-12 | A frozen archive: open a file only when a link points to it |

Writing cheaply:

- Write what changed, never a restatement. A reference sentence says what is true now; how it came to be goes to
  history.
- A job of several tasks is a milestone with issues, not a plan file. Each issue carries what its author needs.
- Agent memory keeps preferences and hard-won facts, never a task's state.

## Habits

- Find the cause before the fix. A third fix in one place means the model is wrong: stop and re-read it.
- "Done" comes with the command that proves it and its output.
- A bug gets a test that fails before the fix.
- Before reworking something the owner decided, say back what you understood and ask about the edges.

## The move (2026-12)

Until the move finishes:

- The starloom #4/#5 job's remaining tasks are issues in its milestone. Each names its section of
  `docs/superpowers/plans/2026-12-10-one-yardstick-port.md`. Its ledger under `.superpowers/sdd/` is frozen once the
  issues exist.
- The items of `docs/superpowers/open-items.md` move to `owed` issues; the file goes when it is empty.
- The references over 40 KB are split into README and history after the pilot (task 19a).

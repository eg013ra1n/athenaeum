# How we work

The owner sets goals and priorities, makes the decisions, and approves anything that leaves the dev machines or
changes a server: a push to `main` or GitHub, a release, a deploy. Agents do the rest, and the board shows the owner
where every task stands. Read this before taking a task. `CLAUDE.md` holds the code rules; the reference under
`docs/<subsystem>/` holds how each part works.

## Who does what

| Who | Does |
| ---- | ---- |
| Owner | Goals, the order of the queue, decisions, pushes to `main` and GitHub, releases, server changes |
| Claude Code | Author by default: takes a task, runs it to the end, dispatches subagents (skill `lean-execution`); the queue controller hands it the next card (below) |
| Codex | Independent reviewer, called by command (below); author of a task that touches no shared code (CI, tooling) when the owner assigns it |
| Fable | A judge where judgment is asked, called as a fresh agent (Fable's reviews, below): a job's whole branch before it merges, an acceptance task's evidence, three `not ready` in a row or a disputed finding, every plan |

Every task has one author and one reviewer, never the same agent. Fable's reviews come on top of that in four cases
and never make Fable a second reviewer of every task. The dev Mac (16 GB) runs one implementer at a time, so two
authors work in parallel only on tasks that share no file.

## The tracker

GitLab issues of `root/athenaeum` on the home GitLab (`http://192.168.31.208:9080`).

- **A milestone is a job**: tasks that ship together, such as "starloom #4/#5". **An issue is a task**: one session
  of work, one reviewable change. A task too big for one session is split.
- **The board** has the lists Open (the queue, in priority order), `doing`, `review`, `waiting-owner` and Closed. An
  issue carries at most one of the three status labels.
- **`owed`** marks a check owed after a merge (a smoke on real data, a Windows run). The issue stays open until the
  check passes.
- New issues use the template **Task** (`.gitlab/issue_templates/Task.md`).
- `python3 -I scripts/dev/issue.py` reads and writes issues: `list`, `next`, `show`, `new`, `take`, `comment`,
  `state`, `status`, `review`, `milestone`, `setup` (its header lists the arguments). Every agent uses it rather
  than the raw API: it prints only what a task needs, and a status change it cannot confirm is an error. Anything
  it does not cover (a title, a milestone change) is edited in the GitLab page.

## A task, start to end

1. **Open.** An issue from the template. Its title and first lines say in plain words what changes for the user, in
   Russian, for the owner; everything below them, comments included, is in English. **Done when** lists checks anyone
   can observe; **Inputs** name the reference sections and the design or plan section to read.
2. **Take.** A fresh session: "take #N". Read the issue (`issue.py show N`) and what its Inputs name, nothing older:
   no ledgers, no whole plans, no closed issues. From the task's checkout, `issue.py take N` records Branch and Base
   (this HEAD) and moves the issue to `doing`.
3. **Work.** One subagent per phase (`lean-execution`). Run narrow tests while working; the checks table below says
   what runs before review. The subsystem reference (current truth) and its history entry are updated in the same
   commits, so the review sees them.
4. **Review.** `issue.py status N review`, then `issue.py review N --base <Base>` from the task's checkout. It gives
   Codex the commit range, Done when and Inputs, posts the verdict as a comment and prints it; read only the verdict.
   A blocking finding gets a fix commit, and the next review checks the fix and what it touches, not the whole task
   again. Review may run while the slow checks run. Fable also judges in four cases (Fable's reviews, below): a
   job's whole branch before it merges, an acceptance task before it closes, three `not ready` in a row or a disputed
   finding, and every plan.
5. **Close.** A task is done when its reviewed commit is on the branch the issue names and its checks passed: post
   the closing comment, then `issue.py status N done`. A push to `main` or GitHub is its own step on the owner's
   word: a job's milestone ends with a "Merge and push" issue that waits in `waiting-owner`; a lone task waits there
   itself. Whoever pushes closes that issue.
   A branch is deleted once it is merged into `main`, locally and on every remote, without asking (owner,
   2026-12-16), and its worktree with it; a comment on the issue names the branch and its tip first. A branch that
   several issues of a job share stays until the job's merge, and a branch an open issue names stays until that
   issue closes. Whoever sees the merge deletes it: as a rule the session that pushed `main`, or the queue
   controller (below).
6. **Blocked on the owner.** `issue.py status N waiting-owner`, the question as a comment with the recommended answer
   first, and in the chat a push notification and the question itself.

### Fable's reviews

Fable judges where the question is one of judgment rather than a hunt for bugs. The session that needs it (the task
session, or whoever wrote the plan) dispatches a fresh agent with the Agent tool's `model: "fable"` and a brief of one
page at most: the inputs (commit range, spec and plan sections, evidence paths), what to judge, and a return of at
most 80 lines: the verdict, then numbered findings, each marked blocking or not, with the file or path it rests on.
The session posts the verdict and the findings on the issue as a `**Fable · Review**` comment (30 lines at most, as
a review verdict) and acts on them as the table says.

| Case | Fable reads and judges | Then |
| ---- | ---- | ---- |
| **A job's whole branch**, before it merges into `main` (the job's "Merge and push" task, before it asks the owner) | The branch's whole diff against `main`, beside the job's spec and plan, for what per-task reviews cannot see: seams between tasks, a rule kept in one task and broken in another, docs against code | Each finding is fixed, or answered on the issue, before the owner's merge gate |
| **An acceptance task** (Приёмка), before it closes | The evidence: bars fixed before the run, pooled rows rather than selected ones, the outlier frames looked at, the conclusion following from the numbers | A finding it calls blocking reopens the work |
| **A judge**: three `not ready` in a row from Codex on one task, or the author disputes a Codex finding | The open findings, the diff they rest on and the author's answers; one ruling per finding | Its ruling is the one acted on: a finding it upholds gets a fix and the next Codex review; one it drops is answered on the issue with the ruling and no longer holds the close |
| **Every plan**, before the owner sees it (owner, 2026-11-01) | The plan and its inputs | Its findings are folded into the plan, or answered, before the owner reads it |

Fable is never a second reviewer of every task: the weekly limit, and Codex, another model family, catches what
Claude authors miss.

### The issue's text

- The **State** section of the description is one or two lines, replaced in place (`issue.py state N "…"`): what is
  happening now and the next step.
- **One comment per stage**, 15 lines at most (a review verdict, 30). It starts with who wrote it and the result:

  ```text
  **Claude · Work: Analysis writes NULL for "no stars"** (`33a164ff..1a2b3c4`)
  - done: migration 31, model and TS types; old rows rewritten
  - proof: `cargo test -p athenaeum-core db::` → 212 passed; catalog copy reopened twice, same rows
  - next: review
  ```

- Logs, lab output, diffs and tables stay on disk or in CI and are cited by path. They are never pasted into an issue.

### The queue controller

The owner can let the queue run by itself. One controller session takes the top card of Open and hands it to a task
agent, then goes on to the next card. The skill `run-queue` holds the loop and the task agent's brief.

- **Start** on the dev Mac, in the main checkout:
  `caffeinate -i claude --permission-mode auto --remote-control queue "/run-queue"`. Remote Control puts the session
  on the owner's phone, and `caffeinate` keeps the Mac awake. A number after `/run-queue` is the run's task limit
  (default 2).
- **A task agent** is the task session of the flow above: a fresh context per issue, or per "continue #N", with its
  implementers below it, and the same checks and review. The controller reads only its report of 25 lines and the
  issue's status on the board.
- **Questions** come back through the controller, since a task agent cannot reach the owner. The agent posts the
  question on its issue and moves it to `waiting-owner`. The controller sends a push notification and asks the
  owner, posts the answer on the issue, and a fresh agent continues the task. While a question waits, the
  controller takes the next card. The owner answering in GitLab starts the comment with `**Owner`. A push to
  `main` anywhere or to GitHub (the `github` and `all` remotes), a release, a tag, a deploy or a server change needs
  the owner's yes in the controller's chat: every agent writes to GitLab with the owner's token, so a comment there
  is never that approval. A task's own branch or a `test/` or `wintest/` branch pushed to `origin` needs none, nor
  does deleting a branch merged into `main`, on any remote (Close).
- **One task per branch at a time.** An open issue taken with a Base holds its branch until it closes, even once
  reviewed, so a push it waits for carries no other task's commits. Until its last Codex review says `ready` on its
  branch's tip, it also holds its Base..branch wherever that was merged. A card waits while its branch, or the branch
  its new branch starts from, is so held. The controller takes only cards whose Branch line names an existing local
  branch, or reads "a branch from <branch>"; it passes over the rest and tells the owner which. A branch is read only
  as a local branch spelled exactly, by a plain short name (letters, digits and `. _ / -`, not `HEAD`, not under
  `refs/`): a taken issue whose Branch line is not plain holds every card until it is fixed. `issue.py take` applies
  the same rule to a session the owner starts, unless `--force`. It also refuses an issue already taken, since a
  continuing session keeps its Branch and Base, one taken from another branch than it names, and for "a branch from
  <branch>" that branch itself.
- **A merged branch goes.** When an issue the controller dispatched closes, the controller deletes the issue's
  branch if it is merged into `main`, as Close says: locally and on every remote, its worktree with it. A comment
  on the issue and the one line to the owner name the branch and its tip.
- **It stops** at the task limit and when Open has no card it may take. It also stops when an issue it did not
  start is in `doing` or `review` (another session is working), on a task agent's failure or a usage limit, and
  on the owner's word.
- Beyond deleting a merged branch, it never pushes, tags, releases or touches a server itself, and it never
  reorders the board.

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
| `docs/<subsystem>/README.md` | How the part works now, and its rules | At most about 40 KB; updated in the task's own commits, before review; no dated story |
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

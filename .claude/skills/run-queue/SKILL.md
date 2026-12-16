---
name: run-queue
description: Run the task queue as its controller — take the top card of the board's Open list, hand it to one task agent that runs the whole "take #N" flow with its own implementers, relay the questions tasks return to the owner, and go on to the next card. Use when the owner says "веди очередь", "run the queue", "/run-queue", or starts a controller session.
---

# The queue controller

The controller is a thin session the owner reaches by Remote Control. It never does a task's work. Each task runs
in its own **task agent**: a fresh context that is the task session of `docs/process.md` and the skill
`lean-execution`, with its implementers below it. The controller holds only card titles, reports of 25 lines and
the owner's answers, so it stays small however many tasks it runs. The board is the truth: after a restart,
"веди очередь" picks up from it.

Speak to the owner in Russian, one line per event.

## Start

The owner starts it on the dev Mac, in the main checkout:

```bash
caffeinate -i claude --permission-mode auto --remote-control queue "/run-queue"
```

`caffeinate -i` keeps the Mac awake while the session lives. A number after `/run-queue` (or in the owner's words)
is this run's task limit; the default is 2, and "до конца" means no limit.

## The loop

1. `python3 -I scripts/dev/issue.py next --count 3`: the top cards of Open in the board's order, then the issues in
   `doing`, `review` and `waiting-owner`.
2. Choose, in this order:
   - At the run's start, an issue in `doing` or `review`: ask the owner whether it is left over from a stopped run
     (continue it) or another session is working on it (stop the run). Later in the run, such an issue that this run
     did not start means someone else is working: stop.
   - An issue in `waiting-owner`: read its last comment (`issue.py show N --comments 1`).
     - It starts with `**Owner`: the owner has answered, so continue the task.
     - It starts with `**Claude · Question`: the question is still open. Ask it again (below), once per run.
     - Anything else: the issue waits on the owner for something other than a question (a push, a smoke). Leave it.
   - The top card of Open, minus the cards this run found blocked.
3. Tell the owner: "Беру #N — <title>".
4. Dispatch the task agent (the brief below) in the background and wait for its notification. Never poll it and
   never read its transcript.
5. Read its report, then confirm the status from GitLab (`issue.py show N --comments 0 | head -2`), not from the
   report. Act on the status:
   - `done`: one line to the owner (what changed for the user, the commits). One task counted.
   - `waiting-owner`: the question path below.
   - `continue`: its context grew too large; dispatch a fresh agent "continue #N" at once (still the same task).
   - `blocked`: the card waits on another open issue. Tell the owner, skip the card for this run, take the next.
     A second blocked card in a row: stop and ask the owner to order the board.
   - `stopped`, an agent error or a usage-limit message: stop the run, with the cause and the evidence path.
6. Go back to step 1 until a stop rule fires.

## The owner's questions

A task agent cannot ask the owner: it has no AskUserQuestion and no PushNotification. It posts the question on its
issue, moves the issue to `waiting-owner` and returns. The controller then:

1. If the run may take another task, dispatches the next card first, so the queue moves while the question waits.
2. Sends `PushNotification` ("#N: <the question in one line>") and asks the question from the report: the issue
   number and title, the options with the recommended one first. Use `AskUserQuestion` when no task agent is
   running. While one runs, ask in plain text, so a dialog does not hold the queue. A reply in chat is the answer
   either way.
3. Posts the answer on the issue as a comment, `**Owner · Answer** (via the controller)`, with the owner's words.
4. Dispatches "continue #N" with the answer once no other task agent runs, ahead of any new card.

A step that needs the owner's word (a push to `main` or GitHub, a release, a tag, a deploy, a server change) follows
the same path. The task agent prepares everything and asks; on a yes, the "continue #N" brief quotes the owner's
words verbatim. The controller never runs such a step itself.

## Stop rules

- The run's task limit is reached.
- Open has no card this run may take.
- An issue is in `doing` or `review` that this run did not start.
- A task agent returned `stopped`, failed, or hit a usage limit.
- The owner says stop: `TaskStop` the running agent, then `issue.py state N "Stopped by the owner during <stage>;
  continue with \"continue #N\"."`.

At a stop: one message and one `PushNotification`: the tasks this run closed, the questions waiting, the next card.

## Never

- Read code, diffs, logs or transcripts, run builds or tests, or edit files. The controller's tools are
  `issue.py`, the Agent tool and the owner.
- Run two task agents at once: the dev Mac runs one implementer at a time.
- Reorder the board: the order is the owner's.

## The task agent's brief

Agent tool: `subagent_type` general-purpose, no model override, in the background, description "#N <a few
words>". Fill in the angle brackets and leave the rest as it is.

```text
You are the task session for issue #<N> of the Athenaeum repo, dispatched by the queue controller. Mode: <take |
continue: the issue's last comments say where it stands>. <The owner's answer, verbatim, if any.>

Load the skill lean-execution, then run docs/process.md "A task, start to end" exactly as a session the owner
started with "take #<N>" would: issue.py show <N>, its Inputs and nothing older, take, work through subagents,
re-gate their work yourself, the checks, Codex review, close. Differences:
- Before any change: if the issue depends on another issue that is still open (its plan section or Inputs say
  so), change nothing and return `blocked`.
- You cannot ask the owner. Ask only what is the owner's to decide: a product choice, a ruling the plan leaves to
  the owner, a push to main or GitHub, a release, a tag, a deploy, a server change. A method, a number or a
  threshold you decide yourself, after research. Do the work that does not depend on the answer first. Then post
  the question on the issue as a comment starting `**Claude · Question**` (recommended answer first),
  `issue.py status <N> waiting-owner`, and return.
- Work where the issue's Branch says. Never switch the main checkout's branch: a task on another branch works in
  a worktree under .claude/worktrees/<branch>.
- Long commands (the full suite, issue.py review): run them in the background and wait for the notification;
  never poll.
- Past about 250k of context: post the state as a comment and return `continue`.

Return at most 25 lines:
Status: done | waiting-owner | continue | blocked | stopped
Issue: #<N>, the State line as posted
Commits: the range and branch, or none
Checks: one line each, command and result
Question: (waiting-owner) in Russian for an astrophotographer: what it means for the frames or the stack first,
  then the options, recommended first, each with what it changes
Blocked by: (blocked) #M and why
Stopped: (stopped) the cause and the evidence path
Concerns: one line each
```

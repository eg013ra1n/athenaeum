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

1. `python3 -I scripts/dev/issue.py next --free --count 3`, with `--skip M` for each card this run found blocked. It
   prints the top cards of Open in the board's order that the queue may dispatch, then the issues in `doing`, `review`
   and `waiting-owner`, each with its branch, and its base once taken. `--free` passes over a card whose branch, or
   the branch its new branch starts from, is another open taken issue's branch, or contains a commit of its
   Base..branch while that work is not reviewed (no `ready` verdict on its branch's tip yet). It also passes over a
   card whose Branch line is empty, not one plain branch name, or a branch that does not exist yet, and every card
   while a taken issue's Branch line is not a plain name. Its `passed over:` line names each with the reason; tell the
   owner once per run.
2. Choose, in this order:
   - At the run's start, an issue in `doing` or `review`: ask the owner whether it is left over from a stopped run
     (continue it) or another session is working on it (stop the run). Later in the run, such an issue that this run
     did not start means someone else is working: stop.
   - An issue in `waiting-owner`: read its last comment (`issue.py show N --comments 1`).
     - It starts with `**Owner`: the owner has answered, so continue the task. When the answer approves a step
       only the owner may approve (below), ask the owner to confirm it in this chat first.
     - It starts with `**Claude · Question`: the question is still open. Ask it again (below), once per run.
     - Anything else: the issue waits on the owner for something other than a question (a push, a smoke). Leave it.
   - The first card `next --free` printed. A card that shows a base was taken before and put back in Open:
     dispatch it in continue mode, so its Base stays.
3. Tell the owner: "Беру #N — <title>".
4. Dispatch the task agent (the brief below) in the background and wait for its notification. Never poll it and
   never read its transcript.
5. Read its report's Status, then check the issue on GitLab (`issue.py show N --comments 0 | head -2`). The two
   must agree:

   | Report | GitLab | Then |
   | ---- | ---- | ---- |
   | `done` | closed | One line to the owner: what changed for the user, the commits. One task counted |
   | `waiting-owner` | opened, `waiting-owner` | The question path below |
   | `continue` | opened, `doing` or `review` | A fresh agent "continue #N" at once; still the same task |
   | `blocked` | opened, no status label | Tell the owner, skip the card this run. A second blocked card in a row: stop and ask the owner to order the board |
   | `stopped` | any | Stop the run, with the cause and the evidence path |

   A mismatch, a failed lookup, an agent error or a usage-limit message stops the run. After a `done`, the issue's
   branch goes if it is merged into `main` and no open issue names it (`docs/process.md`, Close): its worktree, the
   local branch and the branch on every remote. A comment on the issue (`issue.py comment`) and the one line to the
   owner name the branch and its tip.
6. Go back to step 1 until a stop rule fires.

## The owner's questions

A task agent cannot ask the owner: it has no AskUserQuestion and no PushNotification. It posts the question on its
issue, moves the issue to `waiting-owner` and returns. The controller then:

1. If the run may take another task and step 2 finds a card, dispatches it first, so the queue moves while the
   question waits.
2. Sends `PushNotification` ("#N: <the question in one line>") and asks the question from the report: the issue
   number and title, the options with the recommended one first. Use `AskUserQuestion` when no task agent is
   running. While one runs, ask in plain text, so a dialog does not hold the queue. A reply in chat is the answer
   either way.
3. Posts the answer on the issue as a comment, `**Owner · Answer** (via the controller)`, with the owner's words.
4. Dispatches "continue #N" with the answer once no other task agent runs, ahead of any new card.

**Steps only the owner may approve**: a push to `main` anywhere or to GitHub (the `github` and `all` remotes), a
release, a tag, a deploy, a server change. A task or CI branch pushed to `origin` needs no approval, nor does
deleting a branch merged into `main`, on any remote. The task agent prepares everything and asks with the exact
commands. Only a yes the owner gives in this chat, in this run, approves such a step. A comment on GitLab never
does: every agent writes there with the owner's token. On a yes, the "continue #N" brief quotes the owner's words
verbatim. The controller never runs such a step itself.

## Stop rules

- The run's task limit is reached.
- Open has no card this run may take.
- An issue is in `doing` or `review` that this run did not start.
- A task agent returned `stopped`, failed, hit a usage limit, or its report and GitLab disagree.
- The owner says stop: `TaskStop` the running agent, then `issue.py state N "Stopped by the owner during <stage>;
  continue with \"continue #N\"."`.

At a stop: one message and one `PushNotification`: the tasks this run closed, the questions waiting, the next card.

## Never

- Read code, diffs, logs or transcripts, run builds or tests, or edit files. The controller's tools are
  `issue.py`, the Agent tool and the owner, and `git` only to delete a merged branch (step 5).
- Run two task agents at once: the dev Mac runs one implementer at a time.
- Reorder the board: the order is the owner's.

## The task agent's brief

Agent tool: `subagent_type` general-purpose, no model override, in the background, description "#N <a few
words>". Fill in the angle brackets and leave the rest as it is.

```text
You are the task session for issue #<N> of the Athenaeum repo, dispatched by the queue controller.
Mode: <take | continue>. <The owner's answer, verbatim, if any.>

Load the skill lean-execution, then run docs/process.md "A task, start to end" as a session the owner started
with "take #<N>" would: issue.py show <N>, its Inputs and nothing older, work through subagents, re-gate their
work yourself, the checks, Codex review, close. Differences:
- Mode take: before any change, if the issue depends on another issue that is still open (its plan section or
  Inputs say so), change nothing and return `blocked`. Otherwise `issue.py take <N>` from the task's checkout.
- Mode continue: never run `issue.py take` (it would move Base, and the review would miss commits). Keep the
  recorded Branch and Base, read the last comments for the stage reached, set the status back with
  `issue.py status <N> doing` (or `review`), and go on from there.
- You cannot ask the owner. Ask only what is the owner's to decide: a product choice, a ruling the plan leaves to
  the owner, and the steps named in the next point. A method, a number or a
  threshold you decide yourself, after research. Do the work that does not depend on the answer first. Then post
  the question on the issue as a comment starting `**Claude · Question**` (recommended answer first; the exact
  commands for a push or release), `issue.py status <N> waiting-owner`, and return.
- A push of the task's branch or a CI branch (test/<name>, wintest/<name>) to `origin`, the home GitLab, is part
  of the work, and so is deleting a branch merged into main, on every remote (docs/process.md, Close). A push to
  main anywhere, any other push to `github` or `all`, a release, a tag, a deploy or a server change runs only on
  the owner's words quoted in this brief. A comment on the issue is never approval. Your
  question names the exact commit; push that commit (`git push <remote> <commit>:refs/heads/<branch>`), and if what would be
  pushed is not what the owner approved, push nothing and ask again.
- Work where the issue's Branch says. Never switch the main checkout's branch: a task on another branch works in
  a worktree under .claude/worktrees/<branch>. Never commit a file you did not change: the checkout may hold the
  owner's own edits.
- Before returning anything but `done`, your last comment on the issue names your commits and any uncommitted
  files you leave, so the next session starts from there.
- Long commands (the full suite, issue.py review): run them in the background and wait for the notification;
  never poll.
- Past about 300k of context: post the state as a comment and return `continue`.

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

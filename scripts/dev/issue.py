#!/usr/bin/env python3
"""Read and write Athenaeum's task issues on the home GitLab (docs/process.md).

  issue.py list [--label L] [--milestone M] [--closed]
  issue.py next [--count K] [--skip N]... [--free]   the board's Open list in its own order (top K, default 1),
                                                 then the issues in doing, review and waiting-owner, with branches;
                                                 --free: only cards on an existing branch, or "a branch from <branch>",
                                                 that no other taken issue holds; the rest listed as passed over
  issue.py show N [--comments K]                 description and the last K comments (default 3)
  issue.py new TITLE [--milestone M] [--label L]... [--body-file F|-]   body defaults to the Task template
  issue.py take N [--branch B] [--base REF] [--force]   fill Branch and Base (default: this checkout's HEAD),
                                                 status doing; refuses, unless --force, an issue whose Base is set,
                                                 one naming another branch, and work on another taken issue's branch
  issue.py comment N [--body-file F|-]           default: stdin
  issue.py state N TEXT                          replace the description's "## State" section
  issue.py status N queue|doing|review|waiting-owner|done
  issue.py review N --base REF [--no-post]       Codex reviews REF..HEAD against the issue; the verdict is posted
  issue.py milestone TITLE [--description D]     create it if missing
  issue.py setup                                 labels, the Tasks board and its lists (idempotent)

Token: $GITLAB_TOKEN or ~/.config/athenaeum-ci/gitlab-pat. Host: $ATHENAEUM_GITLAB
(default http://192.168.31.208:9080). Codex: $CODEX, else the ChatGPT app's bundled CLI, else `codex` on PATH.
Run with `python3 -I`; standard library only.
"""

import argparse
import functools
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Any, NoReturn

HOST = os.environ.get("ATHENAEUM_GITLAB", "http://192.168.31.208:9080").rstrip("/")
PROJECT_PATH = os.environ.get("ATHENAEUM_GITLAB_PROJECT", "root/athenaeum")
PROJECT = urllib.parse.quote(PROJECT_PATH, safe="")
STATUS_LABELS = ("doing", "review", "waiting-owner")
LABELS = {
    "doing": ("#1f78d1", "Status: the author is working on it"),
    "review": ("#6699cc", "Status: waiting for or in review"),
    "waiting-owner": ("#dc143c", "Status: needs the owner (a decision, a push, a smoke)"),
    "owed": ("#808080", "A check owed after a merge; open until it passes"),
}
BOARD = "Tasks"
TEMPLATE = Path(__file__).resolve().parents[2] / ".gitlab" / "issue_templates" / "Task.md"
APP_CODEX = "/Applications/ChatGPT.app/Contents/Resources/codex-cli/bin/codex"
PER_PAGE = 100


def section_re(title):
    return re.compile(rf"(^## {title}[ \t]*\n)(.*?)(?=^## |\Z)", re.M | re.S)


STATE_RE = section_re("State")
DONE_RE = section_re("Done when")
INPUTS_RE = section_re("Inputs")
BRANCH_RE = re.compile(r"^- Branch:.*$", re.M)
BRANCH_BASE_RE = re.compile(r"^- Branch:[ \t]*`?([^`·\n]*?)`?[ \t]*·[ \t]*Base:[ \t]*`?([^`\s]*)`?[ \t]*$", re.M)
VERDICT_RE = re.compile(r"verdict:\s*(ready|not ready)", re.I)
REVIEW_HEAD_RE = re.compile(r"^\*\*Codex · Review\*\* \(`[0-9a-f]+\.\.([0-9a-f]+)`\)")


def die(msg: str) -> NoReturn:
    print(f"issue.py: {msg}", file=sys.stderr)
    sys.exit(1)


@functools.lru_cache(maxsize=1)
def token() -> str:
    env = os.environ.get("GITLAB_TOKEN")
    if env:
        return env.strip()
    path = Path.home() / ".config" / "athenaeum-ci" / "gitlab-pat"
    try:
        return path.read_text().strip()
    except OSError as e:
        die(f"no token: set GITLAB_TOKEN or create {path} ({e})")


def request(method, url, what, body=None, ok404=False) -> Any:
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(url, data=data, method=method)
    req.add_header("PRIVATE-TOKEN", token())
    if data is not None:
        req.add_header("Content-Type", "application/json")
    try:
        with urllib.request.urlopen(req, timeout=20) as resp:
            raw = resp.read()
    except urllib.error.HTTPError as e:
        if e.code == 404 and ok404:
            return None
        die(f"{what} -> HTTP {e.code}: {e.read()[:300].decode(errors='replace')}")
    except urllib.error.URLError as e:
        die(f"{what} -> {e.reason} (is the home GitLab reachable?)")
    try:
        return json.loads(raw) if raw else None
    except json.JSONDecodeError:
        die(f"{what} -> not JSON: {raw[:200]!r}")


def api(method, path, params=None, body=None, ok404=False) -> Any:
    url = f"{HOST}/api/v4/projects/{PROJECT}{path}"
    if params:
        url += "?" + urllib.parse.urlencode(params, doseq=True)
    return request(method, url, f"{method} {path}", body, ok404)


def graphql(query, variables) -> Any:
    """The board's order is GraphQL's alone: the REST issues API does not return relative positions."""
    r = request("POST", f"{HOST}/api/graphql", "GraphQL", {"query": query, "variables": variables})
    if not isinstance(r, dict) or r.get("errors") or not r.get("data"):
        errors = r.get("errors") if isinstance(r, dict) else r
        die(f"GraphQL -> {json.dumps(errors)[:300]}")
    return r["data"]


@functools.lru_cache(maxsize=None)
def git_test(*args, no=(1,)) -> bool:
    """A git lookup: True on exit 0, False on an exit code in `no`; any other failure is an error, not an answer."""
    r = subprocess.run(["git", *args], capture_output=True, text=True)
    if r.returncode == 0:
        return True
    if r.returncode in no:
        return False
    die(f"git {' '.join(args)}: {r.stderr.strip() or f'exit {r.returncode}'}")


def git(*args) -> str:
    r = subprocess.run(["git", *args], capture_output=True, text=True)
    if r.returncode != 0:
        die(f"git {' '.join(args)}: {r.stderr.strip()}")
    return r.stdout.strip()


def read_body(arg):
    if arg is None:
        return None
    if arg == "-":
        return sys.stdin.read()
    try:
        return Path(arg).read_text()
    except OSError as e:
        die(f"cannot read {arg}: {e}")


def description(issue):
    return (issue.get("description") or "").replace("\r\n", "\n")


def section(desc, regex):
    m = regex.search(desc)
    return m.group(2).strip() if m else ""


def branch_base(desc):
    """The Inputs line `- Branch: B · Base: X`, either part possibly empty."""
    m = BRANCH_BASE_RE.search(desc)
    return (m.group(1).strip(), m.group(2).strip()) if m else ("", "")


NEW_BRANCH_RE = re.compile(r"^a branch from (\S+)$")


PLAIN_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._/-]*$")


def plain(name):
    """Whether a branch or ref is written the one way this script reads it: a short name of letters, digits and
    . _ / -, not HEAD and not under refs/, that git accepts as a branch name. Anything else is not read as a branch:
    `refs/heads/x`, a branch literally named so, HEAD and a phrase all mean something else somewhere."""
    return bool(name and PLAIN_RE.match(name) and name != "HEAD" and not name.startswith("refs/")
                and git_test("check-ref-format", "--branch", name, no=(1, 128)))


def set_state(desc, text):
    text = text.strip() + "\n"
    if STATE_RE.search(desc):
        desc = STATE_RE.sub(lambda m: m.group(1) + "\n" + text + "\n", desc, count=1)
    else:
        desc = desc.rstrip() + "\n\n## State\n\n" + text
    return desc.rstrip() + "\n"


def status_change(issue, status):
    body = {"remove_labels": ",".join(l for l in STATUS_LABELS if l != status)}
    if status in STATUS_LABELS:
        body["add_labels"] = status
    if status == "done":
        if issue["state"] != "closed":
            body["state_event"] = "close"
    elif issue["state"] == "closed":
        body["state_event"] = "reopen"
    return body


def check_status(issue, status):
    got = set(issue["labels"]) & set(STATUS_LABELS)
    want = {status} if status in STATUS_LABELS else set()
    want_state = "closed" if status == "done" else "opened"
    if got != want or issue["state"] != want_state:
        die(f"#{issue['iid']}: GitLab shows {issue['state']} with {sorted(got) or 'no status label'}; "
            f"wanted {status}")


def milestone_id(title):
    found = [m for m in api("GET", "/milestones", {"title": title}) if m["title"] == title]
    if not found:
        die(f"no milestone titled {title!r}; create it with: issue.py milestone {title!r}")
    return found[0]["id"]


def find_codex():
    if os.environ.get("CODEX"):
        return os.environ["CODEX"]
    if os.access(APP_CODEX, os.X_OK):
        return APP_CODEX
    found = shutil.which("codex")
    if not found:
        die("no codex CLI: set CODEX=/path/to/codex")
    return found


def cmd_list(a):
    params = {"state": "closed" if a.closed else "opened", "per_page": PER_PAGE,
              "order_by": "created_at", "sort": "asc"}
    if a.label:
        params["labels"] = a.label
    if a.milestone:
        params["milestone"] = a.milestone
    issues = api("GET", "/issues", params)
    for i in issues:
        labels = f" [{', '.join(i['labels'])}]" if i["labels"] else ""
        ms = f" ({i['milestone']['title']})" if i.get("milestone") else ""
        print(f"#{i['iid']}{labels} {i['title']}{ms}")
    if len(issues) == PER_PAGE:
        print(f"(first {PER_PAGE} only: narrow with --label or --milestone)", file=sys.stderr)


BOARD_LISTS_Q = """query($p: ID!) { project(fullPath: $p) { boards { nodes { id name
  lists { nodes { id listType } } } } } }"""
OPEN_LIST_Q = """query($p: ID!, $b: BoardID!, $l: ListID, $after: String) { project(fullPath: $p) { board(id: $b) {
  lists(id: $l) { nodes { issues(first: 100, after: $after) { pageInfo { hasNextPage endCursor }
  nodes { iid title description labels { nodes { title } } milestone { title } } } } } } } }"""


def open_list_ids():
    project = graphql(BOARD_LISTS_Q, {"p": PROJECT_PATH}).get("project")
    if not project:
        die(f"GraphQL does not see the project {PROJECT_PATH!r}")
    boards = [b for b in project["boards"]["nodes"] if b["name"] == BOARD]
    if len(boards) != 1:
        die(f"{len(boards)} boards named {BOARD!r}; run issue.py setup")
    lists = [l["id"] for l in boards[0]["lists"]["nodes"] if l["listType"] == "backlog"]
    if not lists:
        die(f"the {BOARD!r} board shows no Open list; turn it on in the board's settings")
    return boards[0]["id"], lists[0]


def card_line(iid, title, labels, milestone, desc, note=""):
    labels = f" [{', '.join(labels)}]" if labels else ""
    ms = f" ({milestone})" if milestone else ""
    branch, base = branch_base((desc or "").replace("\r\n", "\n"))
    where = f" · branch {branch or 'not named'}" + (f", base {base}" if base else "") + (f", {note}" if note else "")
    return f"#{iid}{labels} {title}{ms}{where}"


@functools.lru_cache(maxsize=1)
def local_branches():
    """The local branch names, spelled exactly. Asking git whether refs/heads/<x> exists is not enough: on a
    case-insensitive disk refs/heads/Main finds main, and a short name may be ambiguous with a tag or remote."""
    out = git("for-each-ref", "--format=%(refname)", "refs/heads/")
    return frozenset(r.removeprefix("refs/heads/") for r in out.splitlines() if r)


def reviewed(iid, ref):
    """Whether the issue's last Codex review says `ready` in every verdict it gives and names its branch's tip: then
    Base..branch is reviewed work, which may already be merged elsewhere. Only the issue changes its own branch while
    it is open (held_work keeps everyone else off it), so the tip is its own last commit."""
    if ref is None or ref.removeprefix("refs/heads/") not in local_branches():
        return False
    notes = all_pages(f"/issues/{iid}/notes", {"sort": "desc", "order_by": "created_at"})
    review = next((n["body"] for n in notes if not n.get("system") and REVIEW_HEAD_RE.match(n["body"] or "")), "")
    head = REVIEW_HEAD_RE.match(review)
    verdicts = [v.lower() for v in VERDICT_RE.findall(review)]
    if not head or not verdicts or any(v != "ready" for v in verdicts):
        return False
    if not git_test("rev-parse", "--verify", "--quiet", f"{head.group(1)}^{{commit}}"):
        return False
    return git("rev-parse", "--verify", f"{head.group(1)}^{{commit}}") == git("rev-parse", "--verify", ref)


def branch_holders():
    """The open issues taken (a Base recorded), as (iid, refs/heads/<branch> or None, base, reviewed): each holds its
    branch while open, and until reviewed also Base..branch wherever it was merged. `take` records only plain names;
    a Branch that is not plain (edited by hand, or recorded before this rule) gives None, which holds every card. A
    name differing only in case from a local branch is read as that branch."""
    by_case = {b.casefold(): b for b in local_branches()}
    holders = []
    for i in all_pages("/issues", {"state": "opened", "order_by": "created_at", "sort": "asc"}):
        branch, base = branch_base(description(i))
        if base:
            ref = None
            if plain(branch):
                ref = "refs/heads/" + (branch if branch in local_branches() else by_case.get(branch.casefold(), branch))
            holders.append((int(i["iid"]), ref, base, reviewed(int(i["iid"]), ref)))
    return holders


def takes_over(start, start_ref, ref, base, rev):
    """Whether work starting at `start` (a refs/heads/ ref, as is `start_ref`) would take over from an issue taken
    on `ref` at `base`: its branch, held while it is open even once reviewed (a push it waits for must not carry
    another task's commits); or, until it is reviewed (`rev`), any commit of base..ref among start's ancestors."""
    if ref is None or start_ref == ref:  # card_blocker reports an unreadable holder before asking
        return True
    if rev:
        return False
    if ref.removeprefix("refs/heads/") not in local_branches():
        return False  # the branch is gone: no commit of it can be under start
    r = subprocess.run(["git", "merge-base", "--all", start, ref], capture_output=True, text=True)
    if r.returncode not in (0, 1):
        die(f"git merge-base --all {start} {ref}: {r.stderr.strip() or f'exit {r.returncode}'}")
    # a common ancestor outside base's history is a commit of base..branch that start contains
    return any(not git_test("merge-base", "--is-ancestor", m, base) for m in r.stdout.split())


def work_start(branch):
    """Where a card's work starts, as (start, start_ref, "") or ("", "", why the Branch line cannot be read): a local
    branch with a plain name, spelled exactly, for both "<branch>" and "a branch from <branch>". Nothing else is
    read: a tag, a remote branch, a commit id or an ambiguous name could mean another commit than the card's author
    saw. `next` and `take` both ask here."""
    if not branch:
        return "", "", "no branch to work on"
    new = NEW_BRANCH_RE.match(branch)
    if new:
        start = new.group(1)
        if not plain(start) or start not in local_branches():
            return "", "", f"starts from {start}, not a local branch of this repo with a plain name"
        return f"refs/heads/{start}", f"refs/heads/{start}", ""
    if not plain(branch):
        return "", "", "not one plain branch name"
    if branch not in local_branches():
        return "", "", f"no branch {branch} here yet: write \"a branch from <branch>\""
    return f"refs/heads/{branch}", f"refs/heads/{branch}", ""


def unreadable_holders(holders):
    return ", ".join(f"#{h[0]}" for h in holders if h[1] is None)


def held_work(start, start_ref, holders, me):
    """Why work starting at `start` may not begin, or "": another taken issue's Branch line cannot be read, or the
    start is that issue's branch or holds a commit of its Base..branch. `next` and `take` both ask here."""
    others = [h for h in holders if h[0] != me]
    unreadable = unreadable_holders(others)
    if unreadable:
        return f"{unreadable} taken on a Branch line that is not one plain branch name: fix it first"
    held = [f"#{iid}" for iid, ref, base, rev in others if takes_over(start, start_ref, ref, base, rev)]
    return "would take over the branch or unreviewed work of " + ", ".join(held) if held else ""


def card_blocker(card, holders):
    """Why the queue may not dispatch the card, or "" when it may: an existing branch, or exactly "a branch from
    <branch>", whose start holds no other taken issue's unreviewed work. For an empty Branch `take` would
    record whatever the checkout is on, and a phrase or a new name hides where the work starts."""
    start, start_ref, why = work_start(branch_base(description(card))[0])
    return why or held_work(start, start_ref, holders, int(card["iid"]))


def all_pages(path, params):
    items, page = [], 1
    while True:
        got = api("GET", path, {**params, "per_page": PER_PAGE, "page": page})
        items += got
        if len(got) < PER_PAGE:
            return items
        page += 1


def cmd_next(a):
    if a.count < 1:
        die("--count must be 1 or more")
    git("rev-parse", "--git-dir")  # the branch checks need this repo: outside it, fail rather than pass cards over
    board, open_list = open_list_ids()
    holders = branch_holders()
    skip, cards, after, passed = set(a.skip or ()), [], None, []
    while len(cards) < a.count:
        data = graphql(OPEN_LIST_Q, {"p": PROJECT_PATH, "b": board, "l": open_list, "after": after})
        try:
            page = data["project"]["board"]["lists"]["nodes"][0]["issues"]
        except (KeyError, IndexError, TypeError):
            die("GitLab did not return the board's Open list")
        for i in page["nodes"]:
            if len(cards) >= a.count:
                break
            if int(i["iid"]) in skip:
                continue
            blocker = card_blocker(i, holders)
            if a.free and blocker:
                passed.append(f"#{i['iid']} ({blocker})")
                continue
            cards.append((i, blocker))
        if not page["pageInfo"]["hasNextPage"]:
            break
        after = page["pageInfo"]["endCursor"]
    for i, blocker in cards[: a.count]:
        labels = [l["title"] for l in i["labels"]["nodes"]]
        print("next: " + card_line(i["iid"], i["title"], labels, (i.get("milestone") or {}).get("title"),
                                   i.get("description"), blocker))
    if not cards:
        why = ", or every card is skipped or passed over)" if skip or passed else ")"
        print("next: none (the Open list is empty" + why)
    if passed:
        print("passed over: " + "; ".join(passed))
    for status in STATUS_LABELS:
        for i in all_pages("/issues", {"state": "opened", "labels": status, "order_by": "created_at", "sort": "asc"}):
            ms = i["milestone"]["title"] if i.get("milestone") else None
            print(f"{status}: " + card_line(i["iid"], i["title"], [], ms, i.get("description")))


def cmd_show(a):
    i = api("GET", f"/issues/{a.n}")
    ms = i["milestone"]["title"] if i.get("milestone") else "-"
    print(f"#{i['iid']} {i['title']}")
    print(f"state: {i['state']} · labels: {', '.join(i['labels']) or '-'} · milestone: {ms}")
    print(i["web_url"])
    print()
    print((i.get("description") or "").strip())
    if a.comments <= 0:
        return
    notes = api("GET", f"/issues/{a.n}/notes", {"sort": "desc", "order_by": "created_at",
                                                "activity_filter": "only_comments", "per_page": PER_PAGE})
    notes = [n for n in notes if not n.get("system")]
    for n in reversed(notes[: a.comments]):
        print(f"\n--- {n['created_at'][:16].replace('T', ' ')}")
        print(n["body"].strip())
    if len(notes) > a.comments:
        print(f"\n({len(notes) - a.comments} earlier comments not shown)")


def cmd_new(a):
    body = read_body(a.body_file)
    if body is None:
        body = TEMPLATE.read_text() if TEMPLATE.exists() else ""
    payload = {"title": a.title, "description": body}
    if a.label:
        payload["labels"] = ",".join(a.label)
    if a.milestone:
        payload["milestone_id"] = milestone_id(a.milestone)
    i = api("POST", "/issues", body=payload)
    print(f"#{i['iid']} {i['web_url']}")


def cmd_take(a):
    issue = api("GET", f"/issues/{a.n}")
    named, recorded = branch_base(description(issue))
    if recorded and not a.force:
        die(f"#{a.n} was taken already at Base `{recorded}`: a continuing session keeps Branch and Base "
            "(issue.py status N doing); --force moves them")
    branch = a.branch
    if not branch:
        r = subprocess.run(["git", "symbolic-ref", "--short", "-q", "HEAD"], capture_output=True, text=True)
        if r.returncode != 0:
            die("no branch to record: this checkout's HEAD is detached; check out the task's branch or give --branch")
        branch = r.stdout.strip()
    if not plain(branch) or branch not in local_branches():
        die(f"cannot record the branch {branch!r}: an existing local branch by its short name (letters, digits and "
            ". _ / -, not HEAD or refs/...)")
    if not a.force:
        mine, new = f"refs/heads/{branch}", NEW_BRANCH_RE.match(named)
        if named and not new and branch != named:
            die(f"#{a.n} names the branch {named!r}, not {branch}: take it from that branch's checkout, or --force")
        holders = branch_holders()
        why = ""
        if new:
            start, start_ref, why = work_start(named)
            if why:
                die(f"#{a.n} asks for {named}: {why}")
            if start_ref == mine:
                die(f"#{a.n} asks for {named}: record a new branch of its own, not {branch}")
            why = held_work(start, start_ref, holders, a.n)
        why = why or held_work(mine, mine, holders, a.n)
        if why:
            die(f"#{a.n} cannot be taken on {branch}: {why} (one task per branch; --force takes it anyway)")
    base = git("rev-parse", "--short", a.base or "HEAD")
    line = f"- Branch: `{branch}` · Base: `{base}`"
    desc = description(issue)
    if BRANCH_RE.search(desc):
        desc = BRANCH_RE.sub(lambda _m: line, desc, count=1)
    elif INPUTS_RE.search(desc):
        desc = INPUTS_RE.sub(lambda m: m.group(1) + "\n" + m.group(2).strip() + "\n" + line + "\n\n", desc, count=1)
    else:
        block = "## Inputs\n\n" + line + "\n\n"
        m = STATE_RE.search(desc)
        desc = desc[: m.start()] + block + desc[m.start():] if m else desc.rstrip() + "\n\n" + block
    desc = set_state(desc, f"In progress on `{branch}` from `{base}`.")
    body = status_change(issue, "doing")
    body["description"] = desc
    check_status(api("PUT", f"/issues/{a.n}", body=body), "doing")
    print(f"#{a.n}: doing · {branch} from {base}")


def cmd_comment(a):
    body = read_body(a.body_file or "-")
    if not body or not body.strip():
        die("empty comment, nothing posted")
    api("POST", f"/issues/{a.n}/notes", body={"body": body})
    print(f"#{a.n}: comment posted")


def cmd_state(a):
    desc = description(api("GET", f"/issues/{a.n}"))
    api("PUT", f"/issues/{a.n}", body={"description": set_state(desc, a.text)})
    print(f"#{a.n}: state updated")


def cmd_status(a):
    issue = api("GET", f"/issues/{a.n}")
    check_status(api("PUT", f"/issues/{a.n}", body=status_change(issue, a.status)), a.status)
    print(f"#{a.n}: {a.status}")


def cmd_review(a):
    issue = api("GET", f"/issues/{a.n}")
    desc = description(issue)
    base = git("rev-parse", "--short", a.base)
    head = git("rev-parse", "--short", "HEAD")
    prompt = (
        f"Review the changes of {base}..{head} (`git diff {base}..{head}`) for issue #{a.n}: {issue['title']}.\n\n"
        f"Done when:\n{section(desc, DONE_RE) or '(not stated)'}\n\n"
        f"Inputs (read them only where the diff does not explain itself):\n{section(desc, INPUTS_RE) or '(none)'}\n\n"
        "Change no file. Report blocking findings first, each with the place, a reproduction and the expected "
        "behaviour; then minor ones. End with one line: `verdict: ready` or `verdict: not ready`. 30 lines at most."
    )
    codex = find_codex()
    with tempfile.TemporaryDirectory() as tmp:
        out, log = Path(tmp) / "verdict.md", Path(tmp) / "codex.log"
        with open(log, "w") as lf:
            r = subprocess.run([codex, "exec", "review", "-o", str(out), prompt],
                               stdout=lf, stderr=subprocess.STDOUT)
        verdict = out.read_text().strip() if out.exists() else ""
        if r.returncode != 0 or not verdict:
            tail = "\n".join(log.read_text(errors="replace").splitlines()[-15:])
            die(f"codex review failed (exit {r.returncode}, {codex}):\n{tail}")
    if not VERDICT_RE.search(verdict):
        die(f"codex gave no `verdict:` line; nothing posted. Its answer:\n{verdict}")
    body = f"**Codex · Review** (`{base}..{head}`)\n\n{verdict}"
    if not a.no_post:
        api("POST", f"/issues/{a.n}/notes", body={"body": body})
    print(body)


def cmd_milestone(a):
    found = [m for m in api("GET", "/milestones", {"title": a.title}) if m["title"] == a.title]
    if found:
        m = found[0]
        print(f"exists: {m['title']} (id {m['id']}) {m['web_url']}")
        return
    m = api("POST", "/milestones", body={"title": a.title, "description": a.description or ""})
    print(f"created: {m['title']} (id {m['id']}) {m['web_url']}")


def cmd_setup(_a):
    label_ids = {}
    for name, (color, description) in LABELS.items():
        label = api("GET", f"/labels/{urllib.parse.quote(name, safe='')}", ok404=True)
        if label:
            print(f"label {name}: exists")
        else:
            label = api("POST", "/labels", body={"name": name, "color": color, "description": description})
            print(f"label {name}: created")
        label_ids[name] = label["id"]
    boards = [b for b in api("GET", "/boards", {"per_page": PER_PAGE}) if b["name"] == BOARD]
    if len(boards) > 1:
        die(f"{len(boards)} boards named {BOARD!r}; keep one and run setup again")
    board = boards[0] if boards else api("POST", "/boards", body={"name": BOARD})
    if not boards:
        print(f"board {BOARD}: created")
    listed = {l["label"]["name"] for l in board.get("lists") or [] if l.get("label")}
    for name in STATUS_LABELS:
        if name in listed:
            print(f"board list {name}: exists")
        else:
            api("POST", f"/boards/{board['id']}/lists", body={"label_id": label_ids[name]})
            print(f"board list {name}: created")
    print(f"board: {api('GET', '')['web_url']}/-/boards/{board['id']}")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)

    s = sub.add_parser("list")
    s.add_argument("--label")
    s.add_argument("--milestone")
    s.add_argument("--closed", action="store_true")
    s.set_defaults(func=cmd_list)

    s = sub.add_parser("next")
    s.add_argument("--count", type=int, default=1)
    s.add_argument("--skip", type=int, action="append")
    s.add_argument("--free", action="store_true")
    s.set_defaults(func=cmd_next)

    s = sub.add_parser("show")
    s.add_argument("n", type=int)
    s.add_argument("--comments", type=int, default=3)
    s.set_defaults(func=cmd_show)

    s = sub.add_parser("new")
    s.add_argument("title")
    s.add_argument("--milestone")
    s.add_argument("--label", action="append")
    s.add_argument("--body-file")
    s.set_defaults(func=cmd_new)

    s = sub.add_parser("take")
    s.add_argument("n", type=int)
    s.add_argument("--branch")
    s.add_argument("--base")
    s.add_argument("--force", action="store_true")
    s.set_defaults(func=cmd_take)

    s = sub.add_parser("comment")
    s.add_argument("n", type=int)
    s.add_argument("--body-file")
    s.set_defaults(func=cmd_comment)

    s = sub.add_parser("state")
    s.add_argument("n", type=int)
    s.add_argument("text")
    s.set_defaults(func=cmd_state)

    s = sub.add_parser("status")
    s.add_argument("n", type=int)
    s.add_argument("status", choices=("queue",) + STATUS_LABELS + ("done",))
    s.set_defaults(func=cmd_status)

    s = sub.add_parser("review")
    s.add_argument("n", type=int)
    s.add_argument("--base", required=True)
    s.add_argument("--no-post", action="store_true")
    s.set_defaults(func=cmd_review)

    s = sub.add_parser("milestone")
    s.add_argument("title")
    s.add_argument("--description")
    s.set_defaults(func=cmd_milestone)

    s = sub.add_parser("setup")
    s.set_defaults(func=cmd_setup)

    a = p.parse_args()
    a.func(a)


if __name__ == "__main__":
    main()

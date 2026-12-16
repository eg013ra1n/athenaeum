#!/usr/bin/env python3
"""Read and write Athenaeum's task issues on the home GitLab (docs/process.md).

  issue.py list [--label L] [--milestone M] [--closed]
  issue.py show N [--comments K]                 description and the last K comments (default 3)
  issue.py new TITLE [--milestone M] [--label L]... [--body-file F|-]   body defaults to the Task template
  issue.py comment N [--body-file F|-]           default: stdin
  issue.py state N TEXT                          replace the description's "## State" section
  issue.py status N queue|doing|review|waiting-owner|done
  issue.py milestone TITLE [--description D]     create it if missing
  issue.py setup                                 labels and board lists (idempotent)

Token: $GITLAB_TOKEN or ~/.config/athenaeum-ci/gitlab-pat. Host: $ATHENAEUM_GITLAB
(default http://192.168.31.208:9080). Run with `python3 -I`; standard library only.
"""

import argparse
import functools
import json
import os
import re
import sys
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Any, NoReturn

HOST = os.environ.get("ATHENAEUM_GITLAB", "http://192.168.31.208:9080").rstrip("/")
PROJECT = urllib.parse.quote(os.environ.get("ATHENAEUM_GITLAB_PROJECT", "root/athenaeum"), safe="")
STATUS_LABELS = ("doing", "review", "waiting-owner")
LABELS = {
    "doing": ("#1f78d1", "Status: the author is working on it"),
    "review": ("#6699cc", "Status: waiting for or in review"),
    "waiting-owner": ("#dc143c", "Status: needs the owner (a decision, a push, a smoke)"),
    "owed": ("#808080", "A check owed after a merge; open until it passes"),
}
TEMPLATE = Path(__file__).resolve().parents[2] / ".gitlab" / "issue_templates" / "Task.md"
STATE_RE = re.compile(r"(^## State[ \t]*\n)(.*?)(?=^## |\Z)", re.M | re.S)
PER_PAGE = 100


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


def api(method, path, params=None, body=None) -> Any:
    url = f"{HOST}/api/v4/projects/{PROJECT}{path}"
    if params:
        url += "?" + urllib.parse.urlencode(params, doseq=True)
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(url, data=data, method=method)
    req.add_header("PRIVATE-TOKEN", token())
    if data is not None:
        req.add_header("Content-Type", "application/json")
    try:
        with urllib.request.urlopen(req, timeout=20) as resp:
            raw = resp.read()
    except urllib.error.HTTPError as e:
        die(f"{method} {path} -> HTTP {e.code}: {e.read()[:300].decode(errors='replace')}")
    except urllib.error.URLError as e:
        die(f"{method} {path} -> {e.reason} (is the home GitLab reachable?)")
    try:
        return json.loads(raw) if raw else None
    except json.JSONDecodeError:
        die(f"{method} {path} -> not JSON: {raw[:200]!r}")


def read_body(arg):
    if arg is None:
        return None
    if arg == "-":
        return sys.stdin.read()
    try:
        return Path(arg).read_text()
    except OSError as e:
        die(f"cannot read {arg}: {e}")


def milestone_id(title):
    found = [m for m in api("GET", "/milestones", {"title": title}) if m["title"] == title]
    if not found:
        die(f"no milestone titled {title!r}; create it with: issue.py milestone {title!r}")
    return found[0]["id"]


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
    notes = api("GET", f"/issues/{a.n}/notes",
                {"sort": "desc", "order_by": "created_at", "per_page": PER_PAGE})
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


def cmd_comment(a):
    body = read_body(a.body_file or "-")
    if not body or not body.strip():
        die("empty comment, nothing posted")
    api("POST", f"/issues/{a.n}/notes", body={"body": body})
    print(f"#{a.n}: comment posted")


def cmd_state(a):
    desc = api("GET", f"/issues/{a.n}").get("description") or ""
    text = a.text.strip() + "\n"
    if STATE_RE.search(desc):
        desc = STATE_RE.sub(lambda m: m.group(1) + "\n" + text + "\n", desc, count=1)
    else:
        desc = desc.rstrip() + "\n\n## State\n\n" + text
    api("PUT", f"/issues/{a.n}", body={"description": desc.rstrip() + "\n"})
    print(f"#{a.n}: state updated")


def cmd_status(a):
    issue = api("GET", f"/issues/{a.n}")
    body = {"remove_labels": ",".join(l for l in STATUS_LABELS if l != a.status)}
    if a.status in STATUS_LABELS:
        body["add_labels"] = a.status
    if a.status == "done":
        if issue["state"] != "closed":
            body["state_event"] = "close"
    elif issue["state"] == "closed":
        body["state_event"] = "reopen"
    api("PUT", f"/issues/{a.n}", body=body)
    print(f"#{a.n}: {a.status}")


def cmd_milestone(a):
    found = [m for m in api("GET", "/milestones", {"title": a.title}) if m["title"] == a.title]
    if found:
        m = found[0]
        print(f"exists: {m['title']} (id {m['id']}) {m['web_url']}")
        return
    m = api("POST", "/milestones", body={"title": a.title, "description": a.description or ""})
    print(f"created: {m['title']} (id {m['id']}) {m['web_url']}")


def cmd_setup(_a):
    have = {l["name"]: l for l in api("GET", "/labels", {"per_page": PER_PAGE})}
    for name, (color, description) in LABELS.items():
        if name in have:
            print(f"label {name}: exists")
        else:
            have[name] = api("POST", "/labels",
                             body={"name": name, "color": color, "description": description})
            print(f"label {name}: created")
    boards = api("GET", "/boards")
    if not boards:
        boards = [api("POST", "/boards", body={"name": "Tasks"})]
        print("board Tasks: created")
    board = boards[0]
    listed = {l["label"]["name"] for l in board.get("lists", []) if l.get("label")}
    for name in STATUS_LABELS:
        if name in listed:
            print(f"board list {name}: exists")
        else:
            api("POST", f"/boards/{board['id']}/lists", body={"label_id": have[name]["id"]})
            print(f"board list {name}: created")
    print(f"board: {HOST}/root/athenaeum/-/boards/{board['id']}")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)

    s = sub.add_parser("list")
    s.add_argument("--label")
    s.add_argument("--milestone")
    s.add_argument("--closed", action="store_true")
    s.set_defaults(func=cmd_list)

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

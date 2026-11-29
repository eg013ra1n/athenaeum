#!/usr/bin/env bash
# The short chat announcement of a release, read from RELEASE_NOTES.md on stdin (owner 2026-11-29: the Telegram and
# Discord posts are short, the blog post carries the full notes). Prints markdown:
#
#   <the tagline, without its "Athenaeum vX.Y.Z: " prefix>
#
#   - <each "### " heading under "## What's New">
#
# Under a What's New with no "### " headings, each of its bullets stands for a heading: its bold lead ("**First
# thing.** It does this." gives "First thing."), or the whole line when it has none. Notes with neither a tagline nor
# a What's New print nothing; the notify scripts then fall back to their one-line body.
set -euo pipefail

python3 -c '
import re, sys

lines = sys.stdin.read().splitlines()
out = []

for line in lines:
    s = line.strip()
    if not s:
        continue
    m = re.fullmatch(r"\*(.+)\*", s)
    if m and not s.startswith("**"):
        tagline = re.sub(r"^Athenaeum v\S+:\s*", "", m.group(1)).strip()
        if tagline:
            out.append(tagline[0].upper() + tagline[1:])
    break

section, headings, bullets = None, [], []
for line in lines:
    if line.startswith("## "):
        section = line[3:].strip().replace("’", "\x27").lower()
        continue
    if section != "what\x27s new":
        continue
    if line.startswith("### "):
        headings.append(line[4:].strip())
    elif line.startswith("- "):
        item = line[2:].strip()
        lead = re.match(r"\*\*(.+?)\*\*", item)
        bullets.append(lead.group(1).strip() if lead else item)

highlights = headings or bullets
if highlights:
    if out:
        out.append("")
    out.extend("- " + h for h in highlights)

print("\n".join(out))
'

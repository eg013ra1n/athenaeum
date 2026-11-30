#!/usr/bin/env bash
# Guard: Perseus's shipped dependency graph stays small, and no shipped graph carries a test-only feature.
#
# 1. Perseus (both packaged variants: `--features tray` and `--no-default-features --features preview`) builds on
#    athenaeum-fits, -net and -transfer only. Its normal graph must not contain athenaeum-core or the heavy crates the
#    core pulls in (the MCP server, ts-rs, zip, trash, r2d2, keyring, starloom); even with dev-dependencies it must not
#    contain athenaeum-core (the tests use starloom's writer and the net/transfer test doubles instead).
# 2. `athenaeum-net` and `athenaeum-transfer` carry a `test-support` feature (the loopback transport doubles, and in
#    net the "fs blob stores never collect unless armed" switch). No shipped graph (Perseus in both variants, the web
#    server, the desktop shell) may switch it on; only dev-dependencies and core's own `test-support` do.
#
# 3. Two features Perseus used to get through athenaeum-core are named in its own manifest and must stay on in both
#    variants' no-dev graph: `regex-syntax` `unicode` (the umbrella; an `ATHENAEUM_LOG` field-value regex with `\d`
#    fails to compile without its perl class) and `flate2` `zlib-rs` (the backend of compressed-FITS previews, which
#    both packaged variants build; the default is miniz_oxide).
#
# `--target all` everywhere: `keyring` is a target-scoped dependency (macOS and Windows) and a Linux host would not see
# it otherwise. Prints the offending lines of every violated rule and exits 1 (a cargo failure exits at once).
set -uo pipefail

cd "$(dirname "$0")/../../.."

FORBIDDEN_NORMAL='^(athenaeum-core|rmcp|ts-rs|zip|trash|r2d2|keyring|starloom) v'
FORBIDDEN_WITH_DEV='^athenaeum-core v'
# Each entry is "<label>|<cargo flags>".
PERSEUS_VARIANTS=(
  "tray|--features tray"
  "headless|--no-default-features --features preview"
)

status=0

for entry in "${PERSEUS_VARIANTS[@]}"; do
  label="${entry%%|*}"
  flags="${entry#*|}"

  # shellcheck disable=SC2086
  tree="$(cargo tree -p perseus -e normal --target all --prefix none $flags 2>&1)" || {
    echo "check_perseus_tree: cargo tree failed for perseus ($label):" >&2
    echo "$tree" >&2
    exit 1
  }
  bad="$(printf '%s\n' "$tree" | grep -E "$FORBIDDEN_NORMAL" | sed 's/ (\*)//' | sort -u || true)"
  if [ -n "$bad" ]; then
    echo "FAIL: perseus ($label) normal dependency graph contains:" >&2
    printf '%s\n' "$bad" >&2
    status=1
  fi

  # shellcheck disable=SC2086
  tree="$(cargo tree -p perseus -e normal,dev --target all --prefix none $flags 2>&1)" || {
    echo "check_perseus_tree: cargo tree (with dev) failed for perseus ($label):" >&2
    echo "$tree" >&2
    exit 1
  }
  bad="$(printf '%s\n' "$tree" | grep -E "$FORBIDDEN_WITH_DEV" | sed 's/ (\*)//' | sort -u || true)"
  if [ -n "$bad" ]; then
    echo "FAIL: perseus ($label) graph with dev-dependencies contains:" >&2
    printf '%s\n' "$bad" >&2
    status=1
  fi

  # The features Perseus must keep on: `-e no-dev,features -i <crate>` prints a `feature "x"` line per enabled feature.
  for want in 'regex-syntax|unicode' 'flate2|zlib-rs'; do
    crate="${want%%|*}"
    feature="${want#*|}"
    # shellcheck disable=SC2086
    tree="$(cargo tree -p perseus -e no-dev,features --target all -i "$crate" --prefix none $flags 2>&1)" || {
      echo "check_perseus_tree: cargo tree -i $crate failed for perseus ($label):" >&2
      echo "$tree" >&2
      exit 1
    }
    if ! grep -qF "$crate feature \"$feature\"" <<<"$tree"; then
      echo "FAIL: perseus ($label) no-dev graph lacks $crate feature \"$feature\" (it used to come through athenaeum-core)" >&2
      status=1
    fi
  done
done

# Shipped graphs: Perseus (both variants), the web server and the desktop shell. `-e normal,build,features` prints a
# `feature "x"` node under the crate that enabled it, so a `test-support` node under `-i <crate>` means the feature is on.
SHIPPED=(
  "perseus (tray)|-p perseus --features tray"
  "perseus (headless)|-p perseus --no-default-features --features preview"
  "athenaeum-web|-p athenaeum-web"
  "athenaeum-tauri|-p athenaeum-tauri"
)

for entry in "${SHIPPED[@]}"; do
  label="${entry%%|*}"
  flags="${entry#*|}"
  for crate in athenaeum-net athenaeum-transfer; do
    # shellcheck disable=SC2086
    tree="$(cargo tree $flags -e normal,build,features --target all -i "$crate" 2>&1)" || {
      echo "check_perseus_tree: cargo tree -i $crate failed for $label:" >&2
      echo "$tree" >&2
      exit 1
    }
    bad="$(printf '%s\n' "$tree" | grep -F 'feature "test-support"' || true)"
    if [ -n "$bad" ]; then
      echo "FAIL: $label graph switches on test-support under $crate:" >&2
      printf '%s\n' "$bad" >&2
      status=1
    fi
  done
done

if [ "$status" -eq 0 ]; then
  echo "check_perseus_tree: OK"
fi
exit "$status"

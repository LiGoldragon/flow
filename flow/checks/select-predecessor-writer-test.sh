#!/usr/bin/env bash
set -euo pipefail

# The test name and at least one test binary: a glob that matched nothing, or
# a build that produced no test binary, is a loud failure, never an empty
# search that selects nothing.
if (( $# < 2 )); then
  echo 'usage: select-predecessor-writer-test.sh TEST_NAME TEST_BINARY [TEST_BINARY ...]' >&2
  exit 2
fi
test_name=$1
shift

scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
listing=$scratch/listing
listing_stderr=$scratch/stderr
selected=

for candidate do
  # Let libtest finish writing its complete listing and record its own
  # status. A successful grep must not hide a failed listing producer or
  # close its output early while it still has data to write.
  list_status=0
  "$candidate" --list --ignored >"$listing" 2>"$listing_stderr" || list_status=$?
  if (( list_status != 0 )); then
    printf '%s: listing failed (exit %s) for %s\n' "$candidate" "$list_status" "$test_name" >&2
    cat -- "$listing_stderr" >&2
    exit 1
  fi

  match_status=0
  matches=$(grep -Fxc -- "$test_name: test" "$listing") || match_status=$?
  if (( match_status > 1 )); then
    printf '%s: could not read listing for %s (grep exit %s)\n' "$candidate" "$test_name" "$match_status" >&2
    exit 1
  fi
  if (( matches == 0 )); then
    continue
  fi
  if (( matches > 1 )); then
    printf 'ambiguous listing for %s: %s lists it %s times\n' "$test_name" "$candidate" "$matches" >&2
    exit 1
  fi
  if [[ -n "$selected" ]]; then
    printf 'ambiguous listing for %s: both %s and %s list it\n' "$test_name" "$selected" "$candidate" >&2
    exit 1
  fi
  selected=$candidate
done

if [[ -z "$selected" ]]; then
  printf 'no test binary lists %s\n' "$test_name" >&2
  exit 1
fi
printf '%s\n' "$selected"

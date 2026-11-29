#!/usr/bin/env bash
# Offline contract for the migration test-binary selector.
set -euo pipefail
selector=${1:?selector script required}
[[ -r "$selector" ]] || { echo "selector is not readable: $selector" >&2; exit 64; }
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
expected='store::request_id_migration_process::actual_predecessor_memory_evolves_serves_and_refuses_malformed_policy_without_writing'
write_candidate() {
  local path=$1 listing=$2 status=${3:-0} error=${4:-}
  cat >"$path" <<SCRIPT
#!$BASH
set -u
if [[ "\$1 \$2" != "--list --ignored" ]]; then exit 64; fi
if [[ -n $(printf '%q' "$error") ]]; then printf '%s\\n' $(printf '%q' "$error") >&2; fi
printf '%s\\n' $(printf '%q' "$listing")
exit $status
SCRIPT
  chmod +x "$path"
}
run_selector() {
  local out=$1 err=$2; shift 2
  "$BASH" "$selector" "$expected" "$@" >"$out" 2>"$err"
}
assert_empty() { [[ ! -s $1 ]] || { echo "expected no stdout: $(cat "$1")" >&2; return 1; }; }
# Unique exact match beats a near-match and prints exactly the selected filename.
write_candidate "$root/near" "${expected}_extra: test"
write_candidate "$root/exact" "$expected: test"$'\nlate listing line'
out=$root/unique.out; err=$root/unique.err
run_selector "$out" "$err" "$root/near" "$root/exact" || { cat "$err" >&2; exit 1; }
printf '%s\n' "$root/exact" | cmp -s - "$out" || { echo 'unique selection stdout mismatch' >&2; exit 1; }
[[ ! -s $err ]] || { echo 'unexpected unique diagnostics' >&2; exit 1; }
# A producer failure is fatal even when it emitted the exact name.
write_candidate "$root/failing" "$expected: test" 42 'producer failed'
out=$root/failing.out; err=$root/failing.err
if run_selector "$out" "$err" "$root/exact" "$root/failing"; then echo 'failing producer accepted' >&2; exit 1; fi
assert_empty "$out"
grep -Fq "$root/failing" "$err"; grep -Fq 'listing failed (exit 42)' "$err"; grep -Fq 'producer failed' "$err"
# No exact line is a typed missing-match failure.
write_candidate "$root/other" 'some::other::test'
out=$root/missing.out; err=$root/missing.err
if run_selector "$out" "$err" "$root/other"; then echo 'missing match accepted' >&2; exit 1; fi
assert_empty "$out"; grep -Fq "no test binary lists $expected" "$err"
# Multiple exact lines are ambiguous.
write_candidate "$root/ambiguous" "$expected: test"$'\n'"$expected: test"
out=$root/ambiguous.out; err=$root/ambiguous.err
if run_selector "$out" "$err" "$root/ambiguous"; then echo 'duplicate listing accepted' >&2; exit 1; fi
assert_empty "$out"; grep -Fq 'ambiguous' "$err"

write_candidate "$root/second" "$expected: test"
if run_selector "$out" "$err" "$root/exact" "$root/second"; then echo 'ambiguous binaries accepted' >&2; exit 1; fi
assert_empty "$out"; grep -Fq 'ambiguous' "$err"

printf 'PASS: selector contract
'

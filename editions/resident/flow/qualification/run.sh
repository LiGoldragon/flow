#!/bin/sh
# Launch exactly one qualification in a fresh, loopback-only seat on Prometheus.
set -eu

usage() {
    echo "usage: BWRAP=/nix/store/.../bin/bwrap PYTHON=/nix/store/.../bin/python3 $0 smoke FLOW CONFIGURE" >&2
    echo "       $0 native FLOW CONFIGURE CURRICULUM INPUTS CODEX HERDR FLOW_ID SS" >&2
    echo "       $0 cohort FLOW CONFIGURE CURRICULUM INPUTS" >&2
    exit 2
}

[ "$(hostname -s)" = prometheus ] || { echo 'Use disposable Prometheus seats only.' >&2; exit 2; }
[ "$#" -ge 3 ] || usage
case "$1:$#" in
    smoke:3|native:9|cohort:5) ;;
    *) usage ;;
esac
: "${BWRAP:?specify the immutable Bubblewrap executable}"
: "${PYTHON:?specify the immutable Python 3.12+ executable}"

store_path() {
    path=$(realpath -e -- "$1")
    case "$path" in
        /nix/store/*) printf '%s\n' "$path" ;;
        *) echo "Expected a Nix store path: $1" >&2; exit 2 ;;
    esac
}

q=$(realpath -e -- "$(dirname -- "$0")")
mode=$1
flow=$(store_path "$2")
configure=$(store_path "$3")
bwrap=$(store_path "$BWRAP")
python=$(store_path "$PYTHON")
shell=$(store_path /bin/sh)
git=$(store_path "$(command -v git)")
env=$(store_path "$(command -v env)")
# env and true are multicall links; use their bin directory, not the resolved command name.
utilities=$(dirname -- "$env")
search=$utilities:$(dirname -- "$git"):$(dirname -- "$bwrap"):/bin
[ -x "$flow/bin/flow-nexus-daemon" ] && [ -x "$configure" ] || usage
if [ "$mode" != smoke ]; then
    curriculum=$(store_path "$4")
    inputs=$(realpath -e -- "$5")
    case "$inputs" in /tmp/*/*) ;; *) usage ;; esac
    [ "$(stat -c '%u:%a' -- "$(dirname -- "$inputs")")" = "$(id -u):700" ] || usage
    [ -x "$curriculum/bin/curriculum-pair" ] && [ -f "$inputs/revisions.json" ] || usage
    [ -z "$(find "$inputs" -type s -print -quit)" ] || usage
    if [ "$mode" = native ]; then
        codex=$(store_path "$6")
        herdr=$(store_path "$7")
        flow_id=$(store_path "$8")
        ss=$(store_path "$9")
        [ -x "$codex" ] && [ -x "$herdr" ] && [ -x "$flow_id" ] && [ -x "$ss" ] || usage
        [ "$(basename -- "$herdr")" = herdr ] && [ "$(basename -- "$flow_id")" = flow-id ] || usage
        search=$(dirname -- "$flow_id"):$(dirname -- "$herdr"):$search
        set -- --ro-bind "$inputs" /inputs -- "$python" -B "/qualification/$mode.py" "$flow" "$configure" "$curriculum" /inputs "$codex" "$herdr" "$ss"
    else
        set -- --ro-bind "$inputs" /inputs -- "$python" -B "/qualification/$mode.py" "$flow" "$configure" "$curriculum" /inputs
    fi
else
    set -- -- "$python" -B "/qualification/$mode.py" "$flow" "$configure"
fi

printf 'QUALIFICATION %s Flow=%s Configure=%s Curriculum=%s\n' "$mode" "$flow" "$configure" "${curriculum:-none}"
exec "$bwrap" --unshare-all --die-with-parent --new-session \
    --hostname flow-qualification --clearenv --setenv PATH "$search" \
    --ro-bind /nix/store /nix/store --ro-bind "$q" /qualification \
    --symlink "$shell" /bin/sh --dev /dev --proc /proc --tmpfs /tmp --chdir /tmp \
    --file 3 /etc/machine-id "$@" 3<<EOF
$(tr -d '-' </proc/sys/kernel/random/uuid)
EOF

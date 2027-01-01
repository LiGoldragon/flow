#!/bin/sh
# run.sh [<run>-<harness>]...: the runs side by side, each in a place of
# its own under /tmp, with the Claude, the Codex, the OpenCode, the Hermes and
# the Herdr of this machine.
# FLOW is a directory with the pair's programs: what this tree builds, otherwise.
set -e
here=$(dirname "$(readlink -f "$0")")
FLOW=${FLOW:-$(nix build --no-link --print-out-paths "$here/..")/bin}
curriculum=github:LiGoldragon/curriculum/4ae2b382
pair="let flake = builtins.getFlake \"$curriculum\"; in
  (flake.inputs.base.lib.workspace.x86_64-linux { cargoNix = \"\${flake}/Cargo.nix\"; }).binaries \"curriculum\" [ \"text\" ]"
export PATH="$FLOW:$(nix build --impure --no-link --print-out-paths --expr "$pair")/bin:$PATH"
# As in the unit of the Nexus: see UPGRADES.md.
export MALLOC_ARENA_MAX=1
tree() { nix flake prefetch --json "$1" | jq -r .storePath; }
export CURRICULUM_REFERENCE="$(tree "$curriculum")/reference"
export HERDR_RULES="$(tree github:herdrdev/herdr/v0.9.5)/src/detect/manifests"
out=${OUT:-$(mktemp -d)}
[ $# -gt 0 ] || set -- $(for run in day ends menu typed names storm; do echo $run-Claude $run-Codex $run-Served $run-OpenCode $run-Hermes; done)
for run; do
  timeout 600 python3 -B "$here/runs.py" ${run%-*} ${run#*-} > "$out/$run" 2>&1 < /dev/null &
done
wait
for run; do echo "$run: $(tail -1 "$out/$run")"; done
echo "$out"

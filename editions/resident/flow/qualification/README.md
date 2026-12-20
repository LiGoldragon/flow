# Resident Seal/Take qualification

Run these witnesses only on Prometheus, against the **exact resident
aggregate being qualified**. Each command creates a separate Bubblewrap
seat: new network, mount, PID and UTS namespaces, loopback only, private
tmpfs and no inherited service environment. Only the Nix store, these
scripts, and the staged inputs are visible read-only. Native registration
uses real private procfs and a freshly generated fixture machine ID. No
host home, runtime sockets, existing seats or credentials are mounted.
The seat and its processes disappear at exit; keep stdout/stderr outside
it if recording evidence.

| Witness | What it checks |
| --- | --- |
| `smoke.py` | Separate pre-Take Unseal and Take runs. B holds a passive caller; A returns Moved; a different Matrix is refused; the caller is released by Take of the same inode. B writes ordinary place data, retires the successor declaration, and restarts without the switch environment on the original Matrix after both a clean close and a SIGKILL following an audited write. |
| `native.py`, `hold.py` | A scratch X launches and warms an actual Codex 0.177.4 thread in Herdr; A registers it at a Ready endpoint. A live app-server proxy connection is present before Seal, gone by its reply, and independently present for B after Take. The loopback provider holds the second response across the switch. The same FlowId, UUID, Herdr pane, Matrix, open Question and queued Notice survive; B's new Question arrives automatically in the same transcript, without manual Deliver. |
| `cohort.py` | After Take, B composes with its separate Curriculum 0.5.0 (`769e6d11`). The 74 authored address/faculty pairs and all 13 effective fields are independently checked. Old strict gives 74 typed visibility refusals; staged strict, the 31-line strict projection, all eight mixed dual rows and the current dual row give 814 Rehearsed replies. The current row resolves `notion:nexus-start:0.4.0` at Mind `4e3e6e58` and rehearses all 74. No seat is started. |

The native proxy check observes real process/connection custody; it is not
a substitute for a deterministic test that blocks producer drain. The
witnesses use the selected aggregate's own clients. They do not qualify an
older greeting, stock incumbent, live cut, or deployment.

## Stage immutable inputs

From this revision's resident directory, use Python 3.12 or newer, Git,
and local clones containing the exact objects in `revisions.json`. The
five clone names are `Curriculum`, `goldragon-persona`, `psyche-belief`,
`mind-belief` and `field-belief`. Staging reads objects, not worktrees or
branch heads; it does not fetch or check out branches. The input bundle
contains authored private material. Do not commit it or its logs.

```sh
set -eu
q="$PWD/flow/qualification"
local_scratch=$(mktemp -d /tmp/flow-qualification.XXXXXXXX)
remote_scratch=$(ssh -o BatchMode=yes prometheus.goldragon.criome \
  'mktemp -d /tmp/flow-qualification.XXXXXXXX')
python3 -B "$q/stage.py" "$HOME/Code" "$local_scratch/inputs"
rsync -a "$q/" "prometheus.goldragon.criome:$remote_scratch/qualification/"
rsync -a "$local_scratch/inputs/" "prometheus.goldragon.criome:$remote_scratch/inputs/"
printf '%s\n' "$remote_scratch"
```

## Run the three seats

Use the printed private path as `seat` on Prometheus. Supply the final
Flow package path as `FLOW` (not a live profile link). The following
immutable tools are the Prometheus fixture dependencies. Obtain
`CONFIGURE` as `<output>/bin/nexus-configure` from
`nix build --offline --no-link --print-out-paths path:.#nexus-configure`
in the exact resident candidate source directory. The Curriculum path below is the
release package for the Git revision in `revisions.json`, not a checkout
build from current main.

```sh
set -eu
: "${seat:?set the printed Prometheus scratch directory}"
: "${FLOW:?set the exact candidate aggregate in the Nix store}"
export BWRAP=/nix/store/dk88liwfgr1c3zgv1ic54kd01x58if5q-bubblewrap-0.13.1/bin/bwrap
export PYTHON=/nix/store/b27pfnr0b9d0xqjfasrh6nr0lwpfp4zl-python3-3.14.10/bin/python3.14
: "${CONFIGURE:?set nexus-configure from the exact candidate flake}"
CURRICULUM=/nix/store/jsza5csqpaiys4p2rh9h5qyv49qihw58-rust_curriculum-0.5.0-bin
CODEX=/nix/store/ij6d9fkdwq7zs908kncanzd8p67pwpnh-codex-plain-0.177.4/bin/codex
HERDR=/nix/store/y1xm12k0aj4gfdycmlr8k7nahwahz12p-herdr-0.9.5/bin/herdr
FLOW_ID=/nix/store/mnk9wkm71zch8fnmy1lfyi0q226b3yl0-harness-0.6.3/bin/flow-id
SS=/nix/store/ssrpzwlzshz10flavy5xavbq5i6lhsjs-iproute2-7.3.0/bin/ss

"$seat/qualification/run.sh" smoke "$FLOW" "$CONFIGURE" >"$seat/smoke.log" 2>&1
"$seat/qualification/run.sh" native "$FLOW" "$CONFIGURE" "$CURRICULUM" \
  "$seat/inputs" "$CODEX" "$HERDR" "$FLOW_ID" "$SS" >"$seat/native.log" 2>&1
"$seat/qualification/run.sh" cohort "$FLOW" "$CONFIGURE" "$CURRICULUM" \
  "$seat/inputs" >"$seat/cohort.log" 2>&1
```

Require all three exits to be zero and retain the `PASS`, `PROXY FENCE`,
`WITNESS`, `READBACK`, `RESOLVED`, and `ALL COHORTS PASS` lines with the
exact package and source revision. Remove both staging directories after
recording the evidence. Do not retain or copy the private inputs into a
workspace checkout.

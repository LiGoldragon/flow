"""A real Codex/Herdr thread with an in-flight loopback response across Seal/Take."""

import contextlib
import json
import os
from pathlib import Path
import re
import shutil
import signal
import socket
import subprocess as sp
import sys
import tempfile
import time


SESSION = "ercaps"
TARGET = "{ Mind test Terra }"
SLEEPER = "{ Mind queued Terra }"
MODEL = "gpt-5.4"
RECEIPT_WAIT_MS = 2500
SUCCESSOR_DECLARATION = "flow-nexus-switch-successor.datom"
SUCCESSOR_BUDGET = {"FLOW_SWITCH_SUCCESSOR_NODES": "64", "FLOW_SWITCH_SUCCESSOR_DEPTH": "8"}
CURRICULUM_LIMITS = ("10000", "8388608", "25", "1048576", "64")
REGISTRIES = ("PsycheRepository", "MindContext", "FieldContext")
REFERENCE = ("front-matter", "kinds", "legacy-harness-visibility")
BEFORE, QUEUED, AFTER = ("PINNED_ER8W_" + x for x in ("BEFORE", "QUEUED", "AFTER"))
WARMUP = "ER8W_WARMUP"
NATIVE_ID = re.compile(r"[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}")
PANE = re.compile(r"\bw\d+:p\d+\b")


def note(*parts):
    print(*parts, flush=True)


def check_seat():
    if (
        not __debug__
        or os.uname().nodename != "flow-qualification"
        or Path("/home").exists()
        or Path("/run").exists()
    ):
        raise SystemExit("Run this fixture through qualification/run.sh, without python -O")


@contextlib.contextmanager
def isolated_seat(flow, configure, curriculum=None, inputs=None, herdr=None):
    check_seat()
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="flowq.") as root:
        f = Fixture(Path(root), flow, configure, curriculum, inputs, herdr)
        try:
            yield f
        except Exception:
            if f.transcript():
                note("TRANSCRIPTS", [p.name for p in f.transcript()])
            for log in sorted(f.d.glob("*.log")):
                note("LOG", log.name, log.read_text(errors="replace")[-6000:])
            raise
        finally:
            f.finish()


class Fixture:
    def __init__(self, root, flow, configure, curriculum, inputs, herdr):
        self.d = root
        self.bin = Path(flow) / "bin"
        self.configure = Path(configure)
        self.curr = Path(curriculum) / "bin" if curriculum else None
        self.inputs = Path(inputs) if inputs else None
        self.herdr = Path(herdr) if herdr else None
        self.procs = []
        self.env = {
            key: str(self.dir(path))
            for key, path in {
                "HOME": "home",
                "XDG_CONFIG_HOME": "cfg",
                "XDG_RUNTIME_DIR": "run",
                "XDG_STATE_HOME": "state",
                "XDG_DATA_HOME": "data",
                "XDG_CACHE_HOME": "cache",
                "CODEX_HOME": "cx",
                "TMPDIR": "tmp",
            }.items()
        }
        self.dir("work/flows")
        self.dir("links")
        self.env.update(
            USER="fixture",
            LOGNAME="fixture",
            SHELL="/bin/sh",
            PATH=f"{self.bin}:" + os.environ["PATH"],
            TERM="xterm-256color",
            LANG="C.UTF-8",
            GIT_CONFIG_NOSYSTEM="1",
            CODEX_FIXTURE_KEY="disposable-dummy-key",
        )

    def dir(self, name):
        path = self.d / name
        path.mkdir(parents=True, exist_ok=True, mode=0o700)
        return path

    def run(self, args, extra=None, timeout=30, **kwargs):
        p = sp.run(
            list(map(str, args)),
            env=self.env | (extra or {}),
            cwd=self.d / "work",
            capture_output=True,
            text=True,
            timeout=timeout,
            **kwargs,
        )
        if p.returncode:
            raise RuntimeError((args, p.returncode, p.stdout, p.stderr))
        return p.stdout.strip()

    def start(self, tag, args, extra=None, cwd=None):
        with (self.d / f"{tag}.log").open("ab") as out:
            p = sp.Popen(
                list(map(str, args)),
                env=self.env | (extra or {}),
                cwd=cwd or self.d / "work",
                stdin=sp.DEVNULL,
                stdout=out,
                stderr=out,
                start_new_session=True,
            )
        self.procs.append((tag, p))
        return p

    def wait(self, check, what, timeout=75):
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            value = check()
            if value:
                return value
            for tag, process in self.procs:
                if process.poll() not in (None, 0):
                    raise RuntimeError((tag, process.returncode, what))
            time.sleep(0.06)
        raise RuntimeError("missing " + what)

    @staticmethod
    def socket(path):
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as peer:
            try:
                peer.connect(str(path))
            except OSError:
                return False
            return True

    def curriculum_pair(self, tag, place, runtime, state, roots, front_matter=None):
        settings = [f"{name}.{root}" for name, root in zip(REGISTRIES, roots, strict=True)]
        settings += [
            f"RefreshProgram.{shutil.which('true')}",
            f"RecordsDirectory.{self.dir('records-' + tag)}",
        ]
        settings += [
            front_matter if name == "front-matter" and front_matter is not None
            else (self.inputs / "reference" / f"{name}.datom").read_text()
            for name in REFERENCE
        ]
        with (state / "curriculum.deployment").open("wb") as output:
            sp.run(
                [self.curr / "curriculum-compile-deployment"],
                input=("[ " + " ".join(settings) + " ]").encode(),
                stdout=output,
                env=self.env,
                cwd=self.d / "work",
                check=True,
                timeout=30,
            )
        self.start(
            tag,
            [
                self.curr / "curriculum-pair",
                f"{{ {place} {runtime} {state} }}",
                self.curr / "curriculum-nexus",
                self.curr / "curriculum-translator",
                *CURRICULUM_LIMITS,
            ],
        )
        path = runtime / "curriculum.sock"
        self.wait(lambda: self.socket(path), tag)
        return path

    def curriculum(self, place):
        roots = [self.dir(f"{place}/{n}-belief") for n in ("psyche", "mind", "field")]
        for i, root in enumerate(roots, 1):
            (root / "modules.datom").write_text("[]\n")
            (root / ".git").mkdir()
            (root / ".git/HEAD").write_text(f"{i:040x}\n")
        (roots[0] / "intent").mkdir()
        (roots[0] / "intent/fixture_0.md").write_text(
            "---\ndescription: A private toy proof.\ndependencies: []\nplacement: system\n"
            "---\nReply briefly in this disposable fixture.\n"
        )
        (roots[0] / "modules.datom").write_text(
            "[ { { Intent fixture Single.0 } intent/fixture_0.md } ]\n"
        )
        return self.curriculum_pair(
            f"curr-{place}", place, self.dir(f"cr{place}"), self.dir(f"cs{place}"), roots
        )

    def provision(self, name, successor=None):
        runtime = self.dir("r" + name)
        state = self.dir("s" + name)
        config = self.dir(f"cfg/nexus/{name}")
        place = config / "place.datom"
        place.write_text(f"{{ {name} {runtime} {state} }}\n")
        (config / "flow-nexus-native-prompt-receipt-wait-ms.datom").write_text(
            f"{RECEIPT_WAIT_MS}\n"
        )
        self.run([self.configure, f"{{ «{place}» «{config}/flow-nexus.signal» }}"])
        if successor:
            (config / SUCCESSOR_DECLARATION).write_text(
                f"{{ {successor[0]} {successor[1]} }}\n"
            )
        return runtime, state / "flow.sema"

    def daemon(self, name):
        path = self.d / f"notify-{name}"
        extra = {"NOTIFY_SOCKET": str(path)}
        declaration = self.d / f"cfg/nexus/{name}" / SUCCESSOR_DECLARATION
        if declaration.is_file():
            extra |= SUCCESSOR_BUDGET | {"FLOW_SWITCH_SUCCESSOR_FILE": str(declaration)}
        path.unlink(missing_ok=True)
        with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as peer:
            peer.bind(str(path))
            peer.settimeout(75)
            child = self.start(
                name, [self.bin / "flow-nexus-daemon", name], extra
            )
            assert peer.recv(64) == b"READY=1", (name, child.poll())
        return child

    def flow(self, name, call, path=None):
        return self.run(
            [self.bin / "flow", call],
            {"FLOW_SOCKET": str(path or self.d / f"r{name}/flow.sock")},
            timeout=80,
        )

    def meta(self, name, call, show=True):
        place = self.d / "cfg/nexus/flow-nexus.datom"
        place.write_text(f"{{ {name} }}\n")
        answer = self.run([self.bin / "flow-meta", call], timeout=75)
        if show:
            note("META", name, call.split(".")[0], answer)
        return answer

    def transcript(self):
        return sorted((self.d / "cx/sessions").glob("**/*.jsonl"))

    def rows(self):
        for path in self.transcript():
            # Ignore any partial last line still being written by app-server.
            for line in path.read_text().splitlines(keepends=True):
                if line.endswith("\n"):
                    yield json.loads(line)

    def user(self, marker):
        return sum(
            row.get("type") == "response_item"
            and row.get("payload", {}).get("role") == "user"
            and marker in json.dumps(row["payload"])
            for row in self.rows()
        )

    def completed(self):
        return sum(row.get("payload", {}).get("type") == "task_complete" for row in self.rows())

    def delivered(self, name, address, kind, message):
        answer = self.flow(name, f"Send.{{ {address} Soft.{kind}.«{message}» }}")
        note("SEND", name, answer)
        match = re.match(r"SendAccepted\.\{ (\S+) (\d+) .*", answer)
        assert match, answer
        identifier, cursor = match.groups()
        return identifier, int(cursor)

    def finish(self):
        if any(tag == "herdr" and p.poll() is None for tag, p in self.procs):
            with contextlib.suppress(Exception):
                self.run([self.herdr, "--session", SESSION, "server", "stop"], timeout=3)
        for _, process in reversed(self.procs):
            if process.poll() is None:
                with contextlib.suppress(ProcessLookupError):
                    os.killpg(process.pid, signal.SIGTERM)
                try:
                    process.wait(5)
                except sp.TimeoutExpired:
                    with contextlib.suppress(ProcessLookupError):
                        os.killpg(process.pid, signal.SIGKILL)
                    process.wait(5)


def connected_proxies(f, parent, backend, ss):
    """Find this daemon's direct Codex proxies connected to the exact app-server socket."""
    reply = f.run([ss, "-xnpH", "state", "established"])
    rows = [line.split(maxsplit=7) for line in reply.splitlines()]
    # A client transport often has no printable peer pathname. Join both ends
    # of the connected pair by inode, with the pathname on the server's end.
    endpoint = str(backend.resolve(strict=True))  # Codex binds a private canonical path behind its alias.
    target_inodes = {row[6] for row in rows if len(row) >= 7 and row[3] == endpoint}
    processes = set()
    for row in rows:
        if len(row) < 8 or row[4] not in target_inodes:
            continue
        for pid in re.findall(r"\bpid=(\d+)", row[7]):
            path = Path("/proc") / pid
            with contextlib.suppress(FileNotFoundError, ProcessLookupError):
                status = (path / "status").read_text()
                if not re.search(rf"^PPid:\s+{parent.pid}$", status, re.MULTILINE):
                    continue
                args = (path / "cmdline").read_bytes().split(b"\0")[:-1]
                if args[1:] == [b"app-server", b"proxy", b"--sock", os.fsencode(backend)]:
                    processes.add((int(pid), int(row[4])))
    return processes


def native_custody(f, codex, ss):
    d = f.d
    ca, cb = f.curriculum("a"), f.curriculum("b")
    a, matrix = f.provision("a")
    b, _ = f.provision("b", (matrix, cb))
    x, _ = f.provision("x")
    backend = d / "cx.sock"
    wrapper = d / "codex-client"
    wrapper.write_text(f'#!/bin/sh\nexport CODEX_HOME={d / "cx"}\nexec "{codex}" "$@"\n')
    wrapper.chmod(0o700)

    provider = f.dir("provider")
    f.start(
        "provider",
        [sys.executable, "-B", Path(__file__).with_name("hold.py"), MODEL, BEFORE],
        cwd=provider,
    )
    port_file = provider / "port"
    port = f.wait(lambda: port_file.read_text() if port_file.is_file() else "", "loopback provider")
    (d / "cx/config.toml").write_text(
        f"""
model_provider = "local_fixture"
model = "{MODEL}"
approval_policy = "never"
sandbox_mode = "read-only"
[model_providers.local_fixture]
name = "local_fixture"
base_url = "http://127.0.0.1:{int(port)}/v1"
wire_api = "responses"
env_key = "CODEX_FIXTURE_KEY"
[projects."{d / 'work'}"]
trust_level = "trusted"
"""
    )
    f.start("codex", [codex, "app-server", "--listen", f"unix://{backend}"])
    f.wait(lambda: f.socket(backend), "Codex app-server")
    hc = f.dir("cfg/herdr")
    (hc / "config.toml").write_text(f'[agents]\ncodex_executables = ["{wrapper}"]\n')
    f.dir(f"cfg/herdr/sessions/{SESSION}")
    f.start("herdr", [f.herdr, "--session", SESSION, "server"])
    f.wait(lambda: any(f.socket(p) for p in d.glob("**/herdr.sock")), "Herdr socket")
    note("HERDR", f.run([
        f.herdr, "--session", SESSION, "workspace", "create", "--cwd", d / "work",
        "--label", "driver", "--no-focus",
    ]))
    incumbent = f.daemon("a")
    successor = f.daemon("b")
    launcher = f.daemon("x")

    values = {
        "@SOURCE_ROOT@": d / "work", "@CODEX_CLIENT@": wrapper, "@CODEX_HOME@": d / "cx",
        "@CODEX_SOCKET@": backend, "@CODEX_MODEL@": MODEL, "@CAPSULE_RUNTIME@": d,
        "@CURRICULUM_SOCKET@": ca, "@HERDR_SESSION@": SESSION, "@HERDR_CONFIG_ROOT@": d / "cfg",
    }
    for line in (f.inputs / "configure.datom").read_text().splitlines():
        if not line.startswith("Configure.") or line.startswith(
            ("Configure.Thresholds.", "Configure.Harness.{ Claude")
        ):
            continue
        if line.startswith("Configure.Models."):
            line = "Configure.Models.[ { Terra @CODEX_MODEL@ } ]"
        if line.startswith("Configure.Domains."):
            line = "Configure.Domains.[ TestTerra TestQueue ]"
        if line.startswith("Configure.Metaflows."):
            def permaflow(address, domain):
                return (
                    f"{{ {address} Code.{domain} None [] [ intent:fixture:0 ] [] "
                    "Simplified Explicit.[] Maintained Automatic «» [] Default }"
                )
            line = (
                f"Configure.Metaflows.[ {permaflow(TARGET, 'TestTerra')} "
                f"{permaflow(SLEEPER, 'TestQueue')} ]"
            )
        for token, value in values.items():
            line = line.replace(token, str(value))
        for name in ("x", "a"):
            answer = f.meta(name, line, False)
            assert answer.startswith("Configured."), (line, answer)
    for name in ("a", "x"):
        answer = f.meta(name, f"ConfigureSocketLink.Directory.Some.{d}/links")
        assert answer.startswith("SocketLinkConfigured."), answer
    assert f.flow("a", f"Rehearse.{{ {TARGET} Predecessors.0 «Native rehearsal» }}").startswith(
        "Rehearsed."
    )
    started = f.flow("x", f"Start.{TARGET}")
    note("START", started)
    fid_match = re.match(r"Started(?:Dry)?\.\{ (\S+)", started)
    uid_match = NATIVE_ID.search(started)
    assert fid_match and uid_match, started
    fid, uid = fid_match[1], uid_match[0]
    link = d / f"links/{fid}.sock"
    assert link.readlink() == x / "flow.sock"
    assert f.flow("x", f"Current.{TARGET}", link) == f"Current.Awake.{fid}"
    f.delivered("x", TARGET, "Question", WARMUP)
    f.wait(lambda: f.user(WARMUP) == f.completed() == 1, "warm native thread")
    assert f.meta("a", f"Register.{{ {TARGET} {uid} }}") == f"Registered.{fid}"
    assert link.readlink() == a / "flow.sock"
    launcher.terminate()
    assert launcher.wait(35) == 0

    question, seq = f.delivered("a", TARGET, "Question", BEFORE)
    f.wait(lambda: f.user(BEFORE) == 1, "native marker before switch")
    f.wait(lambda: (provider / "held").is_file(), "native response held by provider")
    before = f.meta("a", f"Inspect.{TARGET}")
    pane = PANE.search(before)
    assert uid in before and fid in before and "Ready" in before and pane, before
    queued, qseq = f.delivered("a", TARGET, "Notice", QUEUED)
    assert queued in f.meta("a", f"Inspect.{TARGET}")
    outcomes = f.meta("a", "ReadSendOutcomes")
    assert f"Accepted.{{ {question} {seq} " in outcomes, outcomes
    assert f"Accepted.{{ {queued} {qseq} " in outcomes, outcomes
    image = matrix.stat()

    a_proxies = f.wait(lambda: connected_proxies(f, incumbent, backend, ss), "A app-server subscription")
    assert not connected_proxies(f, successor, backend, ss), "passive B connected to app-server"
    assert f.meta("a", f"Seal.{b}/flow.sock") == f"Sealed.{matrix}"
    assert not connected_proxies(f, incumbent, backend, ss), "A app-server connection survived Seal reply"
    assert link.readlink() == b / "flow.sock"
    assert f.flow("a", "Metaflows") == f"Moved.{b}/flow.sock"
    assert f.meta("b", f"Take.{matrix}") == "Taken"
    b_proxies = f.wait(lambda: connected_proxies(f, successor, backend, ss), "B app-server subscription")
    assert a_proxies.isdisjoint(b_proxies)
    assert not connected_proxies(f, incumbent, backend, ss)
    note("PROXY FENCE", "A disconnected in Seal reply", sorted(a_proxies), "B connected after Take", sorted(b_proxies))
    assert f.flow("b", f"Current.{TARGET}", link) == f"Current.Awake.{fid}"
    after = f.meta("b", f"Inspect.{TARGET}")
    assert all(value in after for value in (uid, fid, pane[0], "Ready", queued)), after
    moved = matrix.stat()
    assert (moved.st_dev, moved.st_ino) == (image.st_dev, image.st_ino)
    assert f.flow("b", f"Answer.{question}") == "AnswerRejected.Open"
    assert f.meta("b", "ReadSendOutcomes") == outcomes
    assert f.flow("b", f"Rehearse.{{ {TARGET} Predecessors.0 «Successor rehearsal» }}").startswith(
        "Rehearsed."
    )
    assert f.completed() == 1 and not (provider / "expired").exists(), "held turn escaped"
    (provider / "release").touch()
    f.wait(lambda: f.completed() >= 2, "Codex completed held turn")
    post, pseq = f.delivered("b", TARGET, "Question", AFTER)
    f.wait(lambda: f.user(AFTER) == 1, "automatic native delivery after Take")
    assert not (provider / "expired").exists()
    assert len(f.transcript()) == 1 and uid in f.transcript()[0].name
    assert all(f.user(mark) == 1 for mark in (WARMUP, BEFORE, QUEUED, AFTER))
    assert sum(tag == "codex" and p.poll() is None for tag, p in f.procs) == 1
    assert seq < qseq < pseq
    note(
        "WITNESS",
        f"FlowId={fid} Native={uid} Pane={pane[0]} Matrix={image.st_dev}:{image.st_ino} "
        f"Question={question}:{seq} Queued={queued}:{qseq} After={post}:{pseq} "
        "markers=once delivery=automatic",
    )


def main():
    flow, configure, curriculum, inputs, codex, herdr, ss = sys.argv[1:]
    with isolated_seat(flow, configure, curriculum, inputs, herdr) as f:
        version = f.run([codex, "--version"])
        assert version == "codex-cli 0.177.4", version
        native_custody(f, codex, ss)


if __name__ == "__main__":
    main()

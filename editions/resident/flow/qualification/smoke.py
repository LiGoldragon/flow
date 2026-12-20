"""Plain custody: passive wait, exact-image Take, ordinary B restart, and pre-Take Unseal."""
import os
import re
import signal
import subprocess
import sys

from pathlib import Path

from native import SUCCESSOR_DECLARATION, isolated_seat, note


def exercise(f, *, unseal):
    a, matrix = f.provision("a")
    b_peer = f.d / "not-listening-curriculum.sock"
    b, other = f.provision("b", (matrix, b_peer))
    declaration = f.d / "cfg" / "nexus" / "b" / SUCCESSOR_DECLARATION
    f.daemon("a")
    successor = f.daemon("b")

    # Take replaces the incumbent's configured Curriculum in its first commit.
    # No endpoint in this smoke exercise listens, and no native seat is launched.
    d = f.d
    planned = f.meta(
        "a",
        f"Configure.Nexus.{{ {d}/work "
        f"{{ {d}/inert-client {d}/cx {d}/inert-codex.sock [] }} "
        f"{{ {d}/inert-next-client {d}/cx {d}/inert-next-codex.sock [] }} "
        f"[] [] None None {d}/a-curriculum.sock 60 None smoke «{d}/cfg» }}",
    )
    assert planned.startswith("Configured."), planned
    assert f.flow("a", "Metaflows").startswith("Listed.")
    link = f.d / "links" / "a3b4c5.sock"
    link.symlink_to(a / "flow.sock")
    assert f.meta("a", f"ConfigureSocketLink.Directory.Some.{link.parent}").startswith(
        "SocketLinkConfigured."
    )
    original = matrix.stat()
    assert not other.exists()
    assert declaration.is_file()
    assert f.meta("a", f"Seal.{b}/flow.sock") == f"Sealed.{matrix}"
    assert link.readlink() == b / "flow.sock"
    assert f.flow("a", "Metaflows") == f"Moved.{b}/flow.sock"
    assert f.meta("a", "Configuration") == f"Moved.{b}/flow.sock"

    if unseal:
        assert f.meta("a", "Unseal") == "Unsealed"
        assert link.readlink() == a / "flow.sock"
        assert f.flow("a", "Metaflows", link).startswith("Listed.")
        note("PASS unseal, before any Take")
        return

    call = subprocess.Popen(
        [f.bin / "flow", "Metaflows"],
        env=f.env | {"FLOW_SOCKET": str(link)},
        cwd=f.d / "work",
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        start_new_session=True,
    )
    f.procs.append(("passive-caller", call))

    def has_connected():
        if call.poll() is not None:
            raise AssertionError(("B released a call while passive", call.communicate()))
        active = {
            fields[6] for fields in (
                line.split() for line in Path("/proc/net/unix").read_text().splitlines()[1:]
            ) if fields[5] == "03"
        }
        for path in Path(f"/proc/{call.pid}/fd").iterdir():
            try:
                fd = os.readlink(path)
            except FileNotFoundError:
                continue
            match = re.fullmatch(r"socket:\[(\d+)\]", fd)
            if match and match[1] in active:
                return True
        return False

    f.wait(has_connected, "ordinary caller connected to passive B")
    try:
        raise AssertionError(("B released a call while passive", call.communicate(timeout=0.2)))
    except subprocess.TimeoutExpired:
        pass
    assert f.meta("b", f"Take.{other}").startswith("Refused.")
    assert declaration.is_file()
    assert f.meta("b", f"Take.{matrix}") == "Taken"
    output, stderr = call.communicate(timeout=15)
    assert call.returncode == 0 and output.startswith("Listed."), (output, stderr)
    assert not declaration.exists(), "successful Take did not retire its declaration"
    assert declaration.with_name("flow-nexus.matrix").read_text().strip() == str(matrix)
    moved = matrix.stat()
    assert (moved.st_dev, moved.st_ino) == (original.st_dev, original.st_ino)
    assert not other.exists(), "B created a second Matrix"

    successor.terminate()
    assert successor.wait(timeout=15) == 0
    successor = f.daemon("b")
    # Owned boot may remove the synthetic link because no live FlowId owns it.
    assert f.flow("b", "Metaflows").startswith("Listed.")
    assert str(b_peer) in f.meta("b", "Configuration")
    assert f.meta("b", "Configure.DefaultMinutes.41").startswith("Configured.")
    successor.kill()
    assert successor.wait(timeout=15) == -signal.SIGKILL
    f.daemon("b")
    assert f.flow("b", "Metaflows").startswith("Listed.")
    assert str(b_peer) in f.meta("b", "Configuration")
    restarted = matrix.stat()
    assert (restarted.st_dev, restarted.st_ino) == (original.st_dev, original.st_ino)
    assert not other.exists(), "B restarted on a second Matrix"
    note("PASS take, passive caller released, same Matrix after clean and unclean ordinary B restarts")


def main():
    flow, configure = sys.argv[1:]
    for unseal in (True, False):
        with isolated_seat(flow, configure) as f:
            exercise(f, unseal=unseal)


if __name__ == "__main__":
    main()

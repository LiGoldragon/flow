#!/usr/bin/env python3
"""Run the ignored Herdr routing fixture using two stock, isolated servers.

Usage: python3 checks/herdr-inspection-two-servers.py HERDR FLOW_NEXUS_TEST
No live sockets, panes or configuration are used. Both arguments must be
absolute paths to the input package and the exact Flow Nexus test binary.
"""
import contextlib
import json
import os
import pathlib
import socket
import struct
import subprocess
import sys
import tempfile
import time


def startup(root, herdr, session, children):
    root.mkdir()
    for directory in ("home", "conf", "run", "state"):
        (root / directory).mkdir(mode=0o700)
    environment = {
        "HOME": str(root / "home"),
        "XDG_CONFIG_HOME": str(root / "conf"),
        "XDG_RUNTIME_DIR": str(root / "run"),
        "XDG_STATE_HOME": str(root / "state"),
        "PATH": os.environ["PATH"],
        "TERM": "xterm",
    }
    selected = [herdr, "--session", session]
    parent = root / "conf/herdr"
    if session != "default":
        parent /= f"sessions/{session}"
    endpoint = parent / "herdr.sock"
    with (root / "server.log").open("wb") as log:
        child = subprocess.Popen(
            [*selected, "server"], env=environment, stdin=subprocess.DEVNULL,
            stdout=log, stderr=log,
        )
    children.callback(stop, child)
    deadline = time.monotonic() + 5
    while not endpoint.is_socket():
        assert child.poll() is None, (root / "server.log").read_text()
        if time.monotonic() >= deadline:
            raise TimeoutError(endpoint)
        time.sleep(0.025)
    with socket.socket(socket.AF_UNIX) as peer:
        peer.settimeout(2)
        peer.connect(str(endpoint))
        credentials = peer.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12)
        pid, uid, _ = struct.unpack("3i", credentials)
        assert pid == child.pid and uid == os.getuid()
    subprocess.run(
        [*selected, "workspace", "create", "--cwd", str(root)],
        env=environment, check=True, capture_output=True, timeout=5,
    )
    return child, environment, endpoint, selected


def stop(child):
    if child.poll() is None:
        child.terminate()
        try:
            child.wait(timeout=5)
        except subprocess.TimeoutExpired:
            child.kill()
            child.wait()


def inventory(command, environment):
    reply = subprocess.run(
        [*command, "api", "snapshot"], env=environment,
        check=True, text=True, capture_output=True, timeout=5,
    )
    data = json.loads(reply.stdout)["result"]["snapshot"]
    # Compare stable physical bindings rather than mutable focus/status.
    return [(pane["pane_id"], pane["terminal_id"]) for pane in data["panes"]]


def main():
    if len(sys.argv) != 3 or not all(os.path.isabs(path) for path in sys.argv[1:]):
        raise SystemExit(__doc__)
    herdr, test_binary = sys.argv[1:]
    with tempfile.TemporaryDirectory(prefix="herdr-two-") as temp:
        root = pathlib.Path(temp)
        with contextlib.ExitStack() as cleanup:
            private, env, _, private_cli = startup(root / "next", herdr, "private", cleanup)
            explicit, explicit_env, endpoint, explicit_cli = startup(
                root / "main", herdr, "default", cleanup,
            )
            private_before = inventory(private_cli, env)
            explicit_before = inventory(explicit_cli, explicit_env)
            assert private_before and explicit_before
            fixture_env = env | {
                "FLOW_TEST_HERDR_BIN": herdr,
                "FLOW_TEST_HERDR_PRIVATE": "private",
                "FLOW_TEST_HERDR_EXPLICIT_PID": str(explicit.pid),
                "FLOW_TEST_HERDR_EXPLICIT_SOCKET": str(endpoint),
                "FLOW_TEST_HERDR_UNAVAILABLE_SOCKET": str(root / "absent/herdr/herdr.sock"),
            }
            subprocess.run(
                [test_binary, "--ignored", "--exact",
                 "tests::configuring::herdr_inspection_two_stock_servers_keep_the_private_pane_and_revert"],
                env=fixture_env, check=True, timeout=40,
            )
            assert private.poll() is None and explicit.poll() is None
            assert inventory(private_cli, env) == private_before
            assert inventory(explicit_cli, explicit_env) == explicit_before
            print("Both Herdr server PIDs and pane/terminal inventories are unchanged.")


if __name__ == "__main__":
    main()

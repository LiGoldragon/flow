"""Observe the pinned, unmodified Hermes TUI's own pre-prompt resume result.

Called in native-witness's private namespace. No keystroke, Herdr call, or
terminal-content inference. The TUI writes its active-session file only
after processing the owner response. A missing/mismatched result is failure.
"""
import contextlib
import fcntl
import json
import os
from pathlib import Path
import pty
import select
import signal
import struct
import subprocess
import sys
import termios
import time

config_path, workspace, session_id, stored_id, temp = sys.argv[1:]
cfg = json.loads(Path(config_path).read_text())
directory = Path(temp)
directory.mkdir(mode=0o700)
user = Path(cfg['home'])
env = dict(HOME=str(user), HERMES_HOME=cfg['hermesHome'], CODEX_HOME=str(user / '.codex'),
           PATH=cfg['searchPath'], XDG_RUNTIME_DIR=cfg['runtimeDirectory'],
           XDG_STATE_HOME=str(user / '.local/state'), XDG_CONFIG_HOME=str(user / '.config'),
           XDG_DATA_HOME=str(user / '.local/share'), XDG_CACHE_HOME=str(user / '.cache'),
           TERM='xterm-256color', TMPDIR=temp)
master, slave = pty.openpty()
fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 36, 120, 0, 0))
seen = bytearray()
proc = None
try:
    proc = subprocess.Popen([cfg['hermesExecutable'], '--tui', '--resume', session_id],
                            cwd=workspace, env=env, stdin=slave, stdout=slave, stderr=slave,
                            start_new_session=True)
    os.close(slave)
    deadline = time.monotonic() + cfg['timeoutMs'] / 1000
    while time.monotonic() < deadline and proc.poll() is None:
        evidence = list(directory.glob('hermes-tui-active-session-*.json'))
        if len(evidence) > 1:
            sys.exit('ambiguous TUI session witnesses')
        if evidence:
            try:
                observed = json.loads(evidence[0].read_bytes())['session_id']
            except (OSError, ValueError, KeyError):
                observed = None
            if observed is not None:
                if observed != stored_id:
                    sys.exit('TUI attached to another stored session')
                break
        if select.select([master], [], [], .2)[0]:
            with contextlib.suppress(OSError):
                seen.extend(os.read(master, 65536))
                del seen[:-16384]
    else:
        words = [w for w in (b'setup', b'wizard', b'trust', b'migration', b'permission', b'error',
                             b'required', b'install', b'continue', b'proceed', b'[y/n]', b'resume',
                             b'update', b'config', b'root', b'not found', b'terminal', b'profile',
                             b'non-interactive', b'missing', b'directory', b'model', b'enter') if w in seen.lower()]
        sys.exit('no dry TUI session witness; observed markers: '+', '.join(w.decode() for w in words))
finally:
    if proc is not None:
        with contextlib.suppress(ProcessLookupError):
            os.killpg(proc.pid, signal.SIGTERM)
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            with contextlib.suppress(ProcessLookupError):
                os.killpg(proc.pid, signal.SIGKILL)
            proc.wait()
    os.close(master)

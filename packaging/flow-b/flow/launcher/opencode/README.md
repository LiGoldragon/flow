# OpenCode native adapter

`flow-opencode-adapter /absolute/path/launch-plan.json` runs one OpenCode 2.4.1 seat in the foreground of its terminal. It accepts no prompt argument. The caller owns the plan and the already reserved session id. An example plan (paths and model names are illustrative):

```json
{
  "executable": "/bin/opencode",
  "directory": "/work/example",
  "configurationRoot": "/private/run/flow-opencode",
  "session": "ses_0123456789abCdefghijklmnop",
  "agent": "flow-example",
  "model": "provider/model",
  "effort": "high",
  "systemPrompt": "Review the work.",
  "hook": "/bin/flow-hook",
  "hookConfiguration": "a Flow hook configuration datom",
  "startupTimeoutMs": 30000,
  "shutdownTimeoutMs": 2000,
  "retryIntervalMs": 100,
  "autoApprove": false
}
```

Use a trusted plan file and an existing, private configuration root. The OpenCode executable and hook are trusted local programs. Run with the environment of the intended account and place; the adapter does not sign in, read or copy credentials. One private server does **not** imply one private account database: persistent native data, including the session resumed later, belongs to the OpenCode environment the caller selects.

The adapter claims a directory named for the session without replacing a standing claim. It writes a native agent configuration and report plugin declaration, starts `serve` on a kernel-selected loopback port, and consumes the private listener announcement without printing it. It waits for agent discovery, verifies the effective location, agent, model, variant and system text, then opens the exact native session with that agent and model. A different returned selection is a failure, not a reason to try a default provider. The TUI inherits the terminal; its generated server password goes in the OpenCode client's environment, never in argv. The only approval-policy switch is the plan's explicit `autoApprove`.

TUI exit or an ordinary shutdown signal ends the adapter's children and releases its configuration. Do not reuse or erase a claim left by a hard kill without checking process custody. The adapter never deletes the native session. Reopening the same session requires the same native database and directory.

The report plugin maps events for the requested session only into the hook input format. Native job changes are observations since subscription, not an initial inventory. A failed/interrupted execution claims no assistant response. A hook invocation is **not** a target-side receipt, a dry registration, or proof of a Flow state transition.

This package is not yet selected by the Flow daemon. Flow still has to establish the pane and its actual selected session, record the process incarnation, and observe the ordered native turn across its delivery boundary. A TUI invocation, an idle screen or a session creation reply does not establish those facts.

## Checks

`checks.<system>.opencode-tests` exercises the packaged adapter and plugin using isolated deterministic processes. For an independent native witness run `checks/opencode/native.py --executable /absolute/path/to/opencode` on the builder inside a disposable network namespace with only loopback enabled. Supply `--adapter /path/to/flow-opencode-adapter` to test the packaged executable. It uses a private native data directory and synthetic model server, not the owner's accounts.

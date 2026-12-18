# Hermes native adapter

This is the native side of the Flow integration, pinned for testing to [NousResearch/hermes-agent at 231f45b0](https://github.com/NousResearch/hermes-agent/tree/231f45b0325be2a7aed91a69711ba6873cef64cd). It does **not** by itself add a Flow harness selector, a Curriculum target, or a deployed seat.

The adapter speaks the [shared owner's JSON-RPC protocol](https://github.com/NousResearch/hermes-agent/blob/231f45b0325be2a7aed91a69711ba6873cef64cd/website/docs/developer-guide/programmatic-integration.md). The stock visible UI for a session is the configured Hermes executable with `--tui --resume <full sessionId>` under the same private profile. Creating or resuming a gateway session **does not** prove that the UI attached to it. The stock TUI writes its active-session file after the native resume reply (see `ui-tui/src/app/useSessionLifecycle.ts`); CLI arguments, the requested label, and “ready” on a pane are not that observation.

## Invoke it

`flow-hermes-adapter CONFIG.json` (or `node hermes/adapter.mjs CONFIG.json` on Node 24) reads one UTF-8 JSON object on stdin and writes one JSON object. The configuration is a trusted file, not a secret store. All path values are absolute. Provision the dedicated home and runtime directories privately before running; never point them at a shared user home, existing Codex login or live place.

```json
{
  "hermesExecutable": "/path/to/bin/hermes",
  "home": "/private/flow/user",
  "hermesHome": "/private/flow/user/.hermes",
  "runtimeDirectory": "/private/flow/run",
  "searchPath": "/path/to/required/programs/bin",
  "timeoutMs": 120000
}
```

`create` may start the Hermes profile's local gateway using `gateway attach --start --json`; other operations only discover an existing owner. The attach ticket is captured in memory and presented as a WebSocket subprotocol only to the matching local endpoint. The owner, profile and negotiated protocol are checked. No inherited model keys, proxy, remote gateway URL or CLI login directory is passed to Hermes. The adapter does not set up a service. Closing a viewer does not stop the session or the gateway.

| `op` | Other input fields | Meaning of the success result |
|---|---|---|
| `create` | `requestId, cwd, provider, model, systemPrompt`, optional `reasoning, toolsets` | Hermes returned a session and the requested native model/provider. A request ID belongs to the whole frozen launch; never reuse it for a different launch. |
| `resume` | `sessionId` | Native resume returned that full ID, not a title/“latest” guess. The stored transcript ID may differ from the logical ID. |
| `submit` | `sessionId, submissionId, text` | Exact-session admission with native ID, sequence and status, **not** a read receipt. Persist a unique submission ID before sending. |
| `receipt` | `sessionId, admissionId` | The native outcome for that admission on that profile/session. `queued`, `started`, `unknown` and `terminal` remain distinct. |
| `transcript` | `sessionId`, optional opaque `cursor` | One exact session's page, including reset and truncation flags. A reset invalidates a previous cursor witness. Transcript text is private input/output, not a diagnostic log. |
| `interrupt` | `sessionId, generation` | Outcome of an interrupt fenced with the generation the caller observed. A stale generation is not silently applied to a newer turn. |

Example first input: `{"op":"create","requestId":"launch-001","cwd":"/private/project","provider":"opencode-go","model":"<native model in this plan>","systemPrompt":"<composed system modules>"}`. After verifying native binding, send Flow's startup prompt via `submit`, not `create`. Hermes receives the configured system text through its allowlisted per-session `HERMES_EPHEMERAL_SYSTEM_PROMPT`. It remains Hermes's native system instruction layer, not a claim the adapter has replaced all vendor instructions.

Success is `{"ok":true,"result":{…}}`; failure exits nonzero with a bounded error code. A lost reply, timeout or unknown outcome never causes an automatic resend, fallback provider or approval. A mutating operation with a lost reply is ambiguous. Reconcile with native identity, admission or transcript evidence before proceeding.

## Accounts — separate from the source gate

Hermes documents independent [provider routes](https://github.com/NousResearch/hermes-agent/blob/231f45b0325be2a7aed91a69711ba6873cef64cd/website/docs/integrations/providers.md). `openai-codex` uses Hermes's own device sign-in (`hermes auth add openai-codex`); `opencode-go` uses the key belonging to the [Go subscription](https://opencode.ai/docs/console/go/), entered at Hermes's masked `auth add opencode-go` prompt. Neither the OpenAI API provider nor OpenCode Zen proves subscription use. Use the same isolated account home for sign-in, gateway and visible TUI. Set `auth.adopt_external_logins: false` and leave the private CODEX_HOME empty; never import an incumbent CLI login. Do not put keys in the config above, process arguments, the worktree or a transcript. No real login is necessary for the tests and this change performs none.

## Gates

Run `node --test hermes/*.test.mjs` for the session and transport contract. The fixture for missing/failed discovery suppresses native diagnostics, and a connection loss after submission stays uncertain. The Nix check is `hermes-adapter`.

The independent native witness needs the real pinned Hermes, Node, and an isolated Linux network and PID namespace. Supply an empty private scratch directory. Bring up only loopback inside the namespace and invoke `node hermes/native-witness.mjs /absolute/bin/hermes /absolute/private/scratch 220`. The witness uses a synthetic HTTP model on an ephemeral loopback port; it checks the exact Unicode user text and system-role marker in a single request, native admission settlement, resume and transcript. It also opens the unmodified TUI in a fresh PTY and checks its own pre-prompt session ID, then interrupts a second in-flight turn with the exact generation and observes its terminal interrupted outcome. The fixture declines telemetry rather than consenting to any upload. The enclosing runner owns teardown: exit the PID namespace to reap the gateway, then remove the private scratch (some copied assets are read-only). No personal directory, live Herdr, provider token or external network is needed.

# flow MCP

One flow MCP runs beside each thread, started by its harness. The thread calls
its one tool, `flow`, with a flow datom, the same it would give the flow
command. The server sends that input to the Flow Nexus inside a FromFlowId
that carries the thread's FlowId, and returns the answer as a datom.
flow-meta MCP, the binary `flow-meta-mcp`, does the same for the meta Signal,
with its one tool `flow_meta`.

The tool's one argument is `request`, the datom. The sender is never written
by the thread.

## The FlowId

The server sends the exact FlowId the harness gives, whole, never shortened
and never checked against a claimant. The Nexus resolves its binding or
answers UnknownFlow.

| harness | the FlowId |
|---|---|
| Claude | `FLOW_ID`, which Flow exports to the thread and its dedicated server inherits |
| Codex | the call's `_meta.threadId`, looked up in Flow's binding view: `FLOW_MCP_CODEX_BINDINGS` names its absolute path, a JSON array of `[native thread id, FlowId]` pairs, read on every call; exactly one exact match names the FlowId |

A Codex call is never sent under an inherited `FLOW_ID`, a prefix of its
thread id, or its thread id itself. A missing or unreadable view, an unbound
thread, or a thread bound twice is refused before any socket is opened. A call with no FlowId is refused, and
nothing reaches the Nexus.

## The wire

Each server greets its socket's paired entrance with
`<FromFlowId as signal::Contracted>::greeting()` from flow-mcp-signal
(`ordinary` or `meta`), and requires Greeted with that digest. It sends the
FromFlowId, framed as a 4-byte big-endian length and the rkyv bytes, and
reads one Reply. Answered prints the Signal's Output as datom text, and
UnknownFlow prints `UnknownFlow.<id>`.

    flow-mcp <ordinary-socket>
    flow-meta-mcp <meta-socket>

Streaming inputs are refused, because one tool call cannot return a stream.

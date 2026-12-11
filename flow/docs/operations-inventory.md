# Flow operation inventory

The [inventory](operations-inventory.tsv) lists the complete ordinary and
owner input roots, plus the `Configure` and `Remove` payload roots, at the
pinned revisions below. A row gives the socket, root names, and route.
The exact payloads are in the revision's
[ordinary Signal](../../signal-flow/ethos/signal.ethos) and
[meta Signal](../../meta-signal-flow/ethos/signal.ethos). The CLI takes one
quoted inline Datom; its Place selector and matching binary matter before
any syntax does. A rejected greeting did not reach dispatch.

## Dispatch boundaries

- `connection stream`: ordinary `Observe`, `ObserveSends`, `ObserveSender`,
  `ObserveDeliveries`; meta `ObserveConfiguration`. These use the connection
  adapter's subscription path. `SnapshotSends.None` or
  `SnapshotSends.Some.<cursor>` is the finite ordinary send-ledger read,
  not a subscription. The adapter also returns `LaunchStatus` once; an
  `Observe.Launch` stays a subscription.
- `connection/caller adapter`: admitted sends, batches and reports keep
  their native caller attribution and post-reply semantics. Value-only
  dispatch cannot admit `SendSeveral` as if it were a call on the ordinary
  socket; it explicitly refuses. `Bind`, `Identify`, `IdentifyThread`,
  `Lock`, `Release`, `ArchiveRequest` and `Acknowledge` also have a legacy
  peer adapter path; decoding is not authority to make a native call.
- `generated dispatch`: the remaining roots invoke the typed ordinary or
  meta answer capability. They may return a typed refusal for unmet
  prerequisites; neither decoding nor being allowed on the socket promises
  a native effect. `flow --version` is a CLI-local operation, not a root.

## Versions

| Flow revision | Addressing and differences |
|---|---|
| 0.97.1 `83d6c570` (meta 0.140.0) | 50 ordinary and 49 meta roots; address-oriented control uses `{ Mind example Sol }`. Ordinary request tracking includes `Answer`, `Cancel`, `Silence`, `CloseRequest`; meta has `Readdress`, `DeliverAtAddress` and address/task configuration roots. Meta `Deliver` also exists and already takes a faculty. |
| 0.98.4 `fe676712` (meta 0.145.0) | 46 ordinary and 47 meta roots; the two-field faculty, e.g. `{ Code Example }`, replaces legacy address forms. The six old roots above are gone. Legacy archive observation retained; reading an old archive is not request tracking. Workspace trust, MCP declarations/name, Codex cold resume/poll/timeout, curriculum answer limit, protected and presentation faculties are represented in configuration. |
| 0.98.5 `47284b03` (meta 0.147.0) | Same top-level roots; adds named Codex endpoint declarations/selections and endpoint removal. |
| 0.98.6 `362d775c` (meta 0.147.0) | Same roots and payloads; permissions follow runtime harness configuration. |
| 0.98.7 (meta 0.148.0) | Ordinary contract unchanged. One new meta root, `RemoveFailedLaunchOwner`, with a typed success and refusal. Use the matching owner client. |

There is no `Defer` root, no generic force-delete-by-address, no request to
prove a recipient read a message, and no operation that turns the existing
`StartWithHandover` into a no-wake preparation. An owner may clear an exact
known pre-prompt refusal on 0.98.7; this is not a substitute for retiring an
active or ambiguous native session.

The ordinary messaging/control modules link to
`knowledge:flow-meta-operations:0` and `knowledge:flow-recovery:0` for
operator syntax, refusal meanings, and verification. The Cargo
`operations_inventory` test compares the current TSV rows with the two
generated contracts (four enum surfaces); changed roots fail until the
inventory moves. Keep the operational semantics and examples in the
knowledge modules in step with a root change.

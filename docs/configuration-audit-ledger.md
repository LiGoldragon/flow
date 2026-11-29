# i51r configuration audit ledger

Authority: Primary / flows/12fc26/configuration-audit.md, SHA256
35513f4536a712baa391cdbb6009b3a82cb0429f8f99df8658bbdf071e49a0a4.
The ordered TSV contains exactly one row per numbered finding, 1–219.
Findings 1–10 remain active in the jnek Herdr and adoption gate. Per m1b4,
findings 11–219 are held: no implementation, release, or deployment until
Loom Fable authors the Ethos configuration types and the living reviews
them. The audit numbering and existing proof/release columns are preserved.
When the hold is lifted, the later findings retain their separate release
lanes and original order. A partial
row does not count as fixed. Promotion requires an exact candidate
revision, executed proof artifact with its scope and negatives, and a
separate release disposition tied to the same finding.

## jnek evidence and remaining gate

The inspection-only candidate is Flow
a94b954878d5faa11423c7568a786b54929167dc with meta-signal-flow
05d42d40d4bfd930cb77152dbe291b4e5bd05816. Prometheus receipt:

    /nix/store/qzyvy6ib1x3b9zfaghxigmg2662qmsby-flow-herdr-inspection-two-stock-servers

It runs the ignored test from the exact Flow build against two stock Herdr
0.8.2 processes and independently exercises the matching flow-meta
client against a serving isolated daemon. Typed Configure/readback,
wrong-birth, unavailable-endpoint and forbidden launch-placement answers,
and configuration rollback completed without changing server PIDs or
pane/terminal inventories. The route uses the same credential-checked
connection for its snapshot; an explicit route authorizes no mutation or
path-only watch. This is not proof of a live server switch for native work.

To close the Herdr findings, the launch selector must be distinct from the
logical session and point to a pinned server generation. Admission must pin
that generation on the launch attempt; binding and active work must retain
the pins for physical server, session, pane, native identity and process
birth. Reassigning the selector must not redirect in-flight effects or
existing observers. Commands and watches on explicit routes must use their
verified streams, including cancellation and reconnect. Configure must
declare discovery, client/transport, process launch and supervision policy;
external servers must not be launched or supervised by adding a route.

The in-place gate then needs a two-writer rehearsal with an incumbent that
can durably stop admitting and issuing effects for the exact seat, account
for accepted and possibly-issued requests, and transfer authenticated
lifecycle ingress and exclusive authority. Rollback must withdraw the new
authority first, preserve the accounting, and let only the exact old
controller resume. Stock main's historical adoption path does not transfer
its writer or queue ownership; the two stock ordinary greeting frames were
different on isolated fixtures. A pathname alias does not fix either.
No protected seat is ready for a trial. No route, store, fence or hook on
the deployed systems was modified.

For an isolated place only, using the matching meta contract:

    flow-meta 'Configure.HerdrServers.[ { default /fixture/config/herdr/herdr.sock { PID UID START_TICKS } } ]'
    flow-meta 'Configuration'
    flow-meta 'Configure.HerdrServers.[]'

Supply the actual fixture peer PID, UID and start token. The final command
is the fixture rollback because its previous override family is empty.
A nonempty family rolls back by replacing it with the exact prior list.

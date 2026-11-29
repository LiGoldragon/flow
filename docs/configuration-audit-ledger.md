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
4b7f7ea0acb586c574ea59ee588a94c6f308bf54 with meta-signal-flow
05d42d40d4bfd930cb77152dbe291b4e5bd05816. Prometheus receipt:

    /nix/store/7cq7s329ifip8r644bmbwzfkqd9mpjbs-flow-herdr-inspection-two-stock-servers

It runs the ignored test from the exact Flow build against two stock Herdr
0.8.2 processes and independently exercises the matching flow-meta
client against a serving isolated daemon. Typed Configure/readback,
wrong-birth, unavailable-endpoint and forbidden launch-placement answers,
and configuration rollback completed without changing server PIDs or
pane/terminal inventories. The route uses the same credential-checked
connection for its snapshot; an explicit route authorizes no mutation or
path-only watch. This is not proof of a live server switch for native work.

The same production code first passed the two-server gate at
a94b954878d5faa11423c7568a786b54929167dc (receipt
/nix/store/qzyvy6ib1x3b9zfaghxigmg2662qmsby-flow-herdr-inspection-two-stock-servers).
The broad recovery sweep found two configuration tests that matched a
positional suffix before the new family existed. The test-only follow-up
re-reads typed fields; both corrected tests passed individually, and the
stock two-server gate was rerun above. The exact corrected revision's
Prometheus Flow Nexus recovery suite then passed: 1,158 passed, zero
failed, 11 ignored (the stock two-server case ran separately).
Receipt: /nix/store/zdl70ggjk5vkakx1j6ln6lwdm0s5fw1k-check-flow-nexus.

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

## Active Herdr acceptance matrix (1–10)

| Finding | Release evidence still required |
| ---: | --- |
| 1 | One running Nexus moves only the new-launch selector to a second real Herdr server. Both servers may use the same session and pane IDs; verify delivery uses the exact intended server, not either reused ID. |
| 2 | A declared external server is never spawned by Nexus; for a managed server the launched executable, config roots, session and working directory match the typed declaration. |
| 3 | Prove readiness and configured behavior on managed exit with a disposable service manager. Requalifying a restarted server must not reactivate a stale route reference. |
| 4 | Exercise explicit registry operation with ambient discovery broken and a wrong ambient server available. Failure must not fall through to ambient routing. |
| 5 | Under a blocked native effect, change the new-launch selector. Reopen the isolated Nexus and verify old attempt and seat references still resolve to their original server generation. |
| 6 | Verify the peer on the connection that sends each command or carries each watch. Rebind the pathname between validation and use; wrong birth, timeout, protocol mismatch and saturation must never write to a foreign server. |
| 7 | Verify the declared client path, or declare that the selected direct transport needs no executable. A PATH-shifted binary must never acquire authority over an explicit route. |
| 8 | Show two independent streams with overlapping IDs and generations. Reconnection or cancellation of one route must not move the other's watch or supply false native exit evidence. |
| 9 | Test default and per-address placement before and after a running selector change. Recovery must resume the admitted request's pinned placement, not adopt the current selector. |
| 10 | During concurrent Configure and native work, capture the whole route configuration once per admission and observe the effective generation after commit. Revert the selector without moving existing seats, attempts or watches. |

Treat a server generation as an immutable descriptor, not a mutable
registry row addressed only by session. Pin the generation on the exact
launch reservation before the first native effect, and on the exact Flow
binding before publishing registration or adoption. Keep pinned
descriptors while referenced; rotate a server by declaring a new
generation and changing only future placement. Existing legacy bindings
need independent provenance before requalification. An unreadable
reference does not grant an effect permit.

The adoption gate adds three required checks beyond rows 1–10:

1. Start with a running incumbent, pending queue entries and at least one
   possibly-issued request. Fence only the exact source seat, account for
   both classes without replay, and prove a second controller cannot issue
   an effect before or after the transfer boundary.
2. Run stock hook handshake, caller authentication and lifecycle events
   through an isolated old-path ingress with the same native FlowId,
   process birth, session and pane. Wrong identity, stale binding,
   duplicate report and disconnect must not establish ownership.
3. Fail at each durable cut stage; show the still-authoritative writer and
   the evidence accounting for the accepted and in-flight requests.
   Rollback is a reverse ownership transfer, not just a socket rename.

The table is an acceptance contract, not evidence that the rows passed.

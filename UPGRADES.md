# Flow 1.7.1 — native readiness and receipt

Use one build for the Nexus, translator and hooks. The store opens with
one new mail family. Older rows and reminders retain their existing form.

An ended turn need not have sent Stop. The translator checks whether the
pane is ready, busy, blocked or gone; later sends do not rely on a stale
Working row. Waiting mail stays behind an occupied terminal. A known
unsubmitted attempt stays waiting and is tried when the terminal returns.
Waiting and offered mail are distinct and survive restarting the Nexus.

A native prompt report acknowledges the exact offered messages before a
refresh can close their pane. It does not assert that the model acted on
them. An unconfirmed submission is shown by Read, and not resubmitted on
an uncertain outcome. A Withdrawal also reaches asks still waiting to be
submitted.

Words typed by the living are recorded by the hook before it answers.
They remain in the Matrix until their continuation receives them. Words
received from the predecessor during the switch travel to the successor.

# Flow 1.6.1 — one recipient at refresh (not released)

No store upgrade from 1.6.0; replace the matched Nexus and translator.

A plain send to a flow in a turn waits in the Nexus, not in its terminal.
During a replacement, new mail waits for the first prompt's outcome. The
first prompt carries the handover and startup information, never that mail.
If the successor starts, it takes the mail after its first turn; if start
fails, the predecessor keeps the address and its next turn takes the mail.
Different recipients are independent. The next terminal submission batches
waiting sends in order. A raw SendFlow is refused while that exact flow is
busy or being replaced, never retargeted to the successor.

Previously submitted requests are not submitted again at Refresh or Renew.
Unanswered questions and tasks are still in Read under their original IDs.

Sent admits mail; it does not say the model read it. The waiting mailbox
is in memory, not a crash-recovery log. A failed deferred terminal
submission is journaled under Delivering and not blindly retried.

# Flow 1.6.0 — what could be taken out

This opens the Matrix of Flow 1.5.0. Permaflows go from 5 to 6 as they are:
one asked for its handover stays asked, one that gave it is due its refresh
at its next turn's end. An old pane still ending its last turn is not carried
over. The settings are not upgraded: they are compiled again.

Both programs run in one directory, their place, and take no argument:

| in the place | whose | what it is |
|---|---|---|
| `flow.memory` | the Nexus | the Matrix: move that of 1.5 here |
| `settings.signal` | the Nexus | what it decides by, read as it starts |
| `programs.signal` | the translator | what it does things with, read at each call |
| `nexus`, `nexus-meta` | the Nexus | sockets, in signal |
| `translator`, `translator-meta`, `tuning` | the translator | sockets, in datoms |

Before the first start `flow-compile`, run in the place, makes the two
`.signal` files from `settings.datom` and `programs.datom`; where one is there
already it is refused. Neither program starts without its own. A socket that
is there already is an error, so a unit takes its own away before each start.

There is one command: `flow <datom>` says it to the socket that FLOW_SOCKET
names, in a flow's pane its own link to `translator`. A person names
`translator-meta` for Configure and Renew, and `tuning` for the programs, said
whole and answered with what is then held. An input that cannot be read is
answered with the datom of why, as any answer. There is no greeting: the two
programs, and every Nexus that calls this one, are of one release.

The tool and the hook of a harness opened by 1.5 do not speak to these
sockets: give each thread its HarnessReset once, after the turnover.

What is called is what happens, and the answer says it:

- Nothing is opened by itself. A harness that is not there is opened again,
  on the same conversation, by the next message to it or by HarnessReset.
- Refresh, Start and Renew ask for no handover. Where none is kept they
  answer NoHandover, and nothing else happens.
- Refresh of a flow in a turn answers RefreshDue with that flow's ID, and is
  done when the turn ends. Renew does not wait for it.
- The old pane is closed as soon as the next flow has taken its first prompt.
- A flow at its size is asked for its handover, and the next one starts at the
  end of that turn. Where it gave none it runs on, and the investigator is
  told once.

The Nexus calls Curriculum itself, in signal, with the words of an address as
they are: an added word begins with a small letter, so it needs a Curriculum
that takes one: 0.8.5, or what follows it.

The settings are two. The Nexus has what it decides by: Curriculum, the
models, how many flows are kept, and how long a reminder that could not be
given waits. The translator has what it does things with: Herdr, the
directories, the hook, the tool, the harnesses, their flags and their keys.
The Nexus holds and sends none of it: an emission names the harness by its
Target alone.

Two texts are gone from the settings: the one for a fallen harness, and the
one that asked for a handover. That is asked by the word HandoverRequest, and
what the tool says of itself says what to do with it. The hooks Ended and
Left are no more.

What a harness does not begin is an error, Unbegun: it was still coming up, or
he had a menu open. For a first prompt the next flow is closed again and the
running one stays; a message is not kept; nothing is tried again. The translator
asks Herdr to wait until the harness has the AgentStatus of the settings: for
Claude `working`, for Codex none, where Herdr does not see it. A turn that is
over before Herdr looks, within a quarter of a second, or in the three seconds
it takes in new rules of its own, is Unbegun too: look before you send again.

What reaches a flow after it was asked for its handover, or in the turn its
refresh waits for, is given to the next one.

The errors of what the translator makes for a flow, its files and the JSON of
its tuning, are Unmade, no longer Herdr's.

StartWith answers StartedWith, RefreshWith RefreshedWith, RenewWith
RenewedWith: each the output of its own input.

A flow keeps the model it was started with: an edited model is the next
flow's. SendFlow finds the flow that runs, and none that ended: UnknownFlow.
HarnessReset closes the old pane once it has all that opens the next. A
handover kept while the next flow starts is the one it is given.

The file of a handover is read once, by the translator, as the next flow is
prompted with it. Where it is not there the next flow is closed again, the
running one stays, and the answer is NoHandoverFile. A flow now reads its
handover as `Handover.Text.«…»`.

A reminder that falls due while the Nexus or Herdr is down, or its harness does
not come up, is given once they are. It ends with the Done of its own Task alone; a Task from no flow has
none, since nobody can answer it.

A line of the journal says whose it is, what was not done, and why:
`{ { Code Flow } Reporting.a6a5f7 UnknownModel.Haiku }`. The hook tells what
the Nexus answered on its standard error.

For Claude, the settings of Next have two hooks more: PreToolUse, which tells
Prompted, so that a flow a goal holds in its turn is Working, and StopFailure,
which tells Rested. What waits while Claude is in a turn, and is taken up when
that turn has ended, calls no hook: until its first tool the flow is Resting.


# Flow 1.5.0 — Curriculum turnover

This opens the Matrix of Flow 1.4.3 after its handover release has run. It
upgrades permaflows and settings from 4 to 5, preserving each stored module
kind as the same word in text form. Every other field and the reminders keep
their values. Use the matched Curriculum 0.22.0 wire and the ordinary and meta
clients of this Flow. Do not open a 1.3 store directly; take the two releases
in order and keep the closed 1.4.3 Matrix before the turnover.


# Flow 1.4.3 — handover per flow

Use the matched Nexus, translator, clients, hook and MCP at Next. Update the
Next settings with them, not ahead of them. The running old Flow and the
1.3.0 boot pin are not changed.

On open, the Matrix evolves the permaflow and settings families from their
1.3.0 definitions. The settings gain an unset investigator address. A kept
text belongs to the current flow if its state was Given, and otherwise to
its predecessor (the last flow where the faculty is down). The reminders
family is unchanged. Do not reopen an upgraded Matrix with 1.3.0; keep a
closed copy before upgrading a live store. Do not reuse a copy opened by an
earlier 1.4 staging build: the final permaflows layout includes the pending
delivery boundary at the ask.

Keep now takes the running flow's address and Text or Path. It starts no
flow. Start and Refresh use the predecessor's own handover; their With forms
use the supplied handover for that start alone, or start without one. Renew
and RenewWith are on meta. The translator reads a Path only for the start.

At the configured size, Flow asks for the handover even if it has one
already. Keep answers the ask, including when it gives the same path; only
after the giving turn ends can automatic refresh start the successor. If
the turn ends without a Keep, the flow runs on and its investigator is told
once. A later Keep can still answer that ask. An unsolicited Keep saves the
handover without starting a successor. Plain Refresh still uses the saved
handover. Until the ask is answered, pending deliveries stay with that
saved handover. The answer leaves all open requests and the deliveries
received since the ask for the successor.

For a cut, keep the closed 1.3.0 copy separately. Apply the staged settings
to the 1.4 working copy before serving it: the old settings teach a Keep
form that the new translator refuses. Reopen any existing harness whose MCP
tool still advertises the old instructions.

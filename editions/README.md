# Flow editions

These are separate Cargo workspaces and Nix flakes, not two modes of one daemon.
From the Git root, choose the source first:

| Edition | Build its package | Contract |
| --- | --- | --- |
| [Resident](resident/flow/README.md) | `nix build ./editions/resident#default` | Tracks open requests and retains earlier client greetings. |
| [Faculty-only](../flow/README.md) | `nix build .#default` | No open-request tracking or earlier greetings. Contains its own launch and configuration changes. |

Run Cargo in the chosen directory with its own lockfile. Keep the daemon,
clients, Matrix and Curriculum peer together. Each edition's `Cargo.toml`
names its release under `[workspace.package]`; the two numbers need not match.

The source merge at `5aef78e` paired faculty-only 0.98.6 with the qualified
resident 0.104.5 tree from `e86f43e49eb6fc55049f0546299b04517f130f74`.
Both included the early Claude Stop fix. The resident startup peer qualified
there was Curriculum 0.4.13, not the older release capsule fixture. That
qualification does not extend to later edits. Keeping both sources here
does not install either one or migrate a Matrix between them.

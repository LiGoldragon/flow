# Flow editions

Git main carries both source lines. The repository root remains Flow 0.98.6, the faculty-only line: its contract does not track open requests or retain older greetings. The resident release line is Flow 0.104.5 in `editions/resident`: its contracts retain request tracking and the existing client greetings. These are separate workspaces, not two modes of one daemon.

Build each from its own directory, using its own Cargo lockfile and Nix flake. Keep each daemon and its clients, Matrix and Curriculum peer together. The tree under `editions/resident` is the tree of the qualified release commit `e86f43e49eb6fc55049f0546299b04517f130f74`; it includes the same early Claude Stop regression as main. Main-only launch and configuration changes remain in the root build. The resident's matched startup edge is qualified against Curriculum 0.4.13; the older release capsule fixture is not that peer.

This source merge is not a deployment, a Matrix migration between editions, or a decision to replace either contract. It changes no installed path or running service.

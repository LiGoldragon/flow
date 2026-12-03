{
  description = "flow-mcp: the Flow Nexus's flow and flow-meta requests as MCP tools.";

  # The build base whose registry admits this cohort: flow-mcp-signal 0.2.0 and
  # meta-signal-flow 0.110.0 beside the flow-ethos 0.56.2 leaf (eig2).
  inputs.base.url = "git+https://github.com/LiGoldragon/build-base.git?ref=refs/heads/candidate/flow-mcp-0.2.3-registry-fbb9266b&rev=88b70731c85ff5a57ec5274c331661e7fb5f84cd";

  # Cargo.nix is generated from Cargo.lock by the build base's crate2nix and
  # committed:  nix run github:LiGoldragon/build-base#crate2nix -- generate
  outputs = { self, base }: base.lib.workspaceOutputs { cargoNix = ./Cargo.nix; };
}

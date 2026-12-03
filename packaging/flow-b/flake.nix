{
  description = "Private Flow B package envelope (joined f44p sources)";

  inputs = {
    base.url = "git+https://github.com/LiGoldragon/build-base.git?ref=refs/heads/candidate/build-base-flow-meta-0.110.0-50d4e65&rev=50d4e65a44c9de78325a00d5fd45b2639e14e7f9";
    mcp-base.url = "git+https://github.com/LiGoldragon/build-base.git?ref=refs/heads/candidate/flow-mcp-0.2.3-registry-fbb9266b&rev=88b70731c85ff5a57ec5274c331661e7fb5f84cd";
    mcp-base.inputs.nixpkgs.follows = "base/nixpkgs";
    mcp-base.inputs.fenix.follows = "base/fenix";
    curriculum = { url = "github:LiGoldragon/Curriculum"; flake = false; };
    curriculum-state-field = { url = "github:LiGoldragon/field-belief"; flake = false; };
    translator = { url = "github:LiGoldragon/translator"; inputs.base.follows = "base"; };
    migration-predecessor.url = "github:LiGoldragon/flow";
  };

  outputs = inputs@{ self, mcp-base, ... }:
    let
      pins = builtins.fromJSON (builtins.readFile ./source-pins.json);
      # The process checks bind to the nested Flow source, not the envelope.
      flow = (import ./flow/flake.nix).outputs (
        (builtins.removeAttrs inputs [ "mcp-base" ]) // {
          self = self // { rev = pins.flow.commit; };
        }
      );
      mcp = (import ./flow-mcp/flake.nix).outputs { inherit self; base = mcp-base; };
    in
    {
      packages = builtins.mapAttrs (system: stream: {
        inherit (stream) default nexus-configure;
        inherit (mcp.packages.${system}) flow-mcp;
      }) flow.packages;
      # Ordinary upstream checks are selectable and are not silently waived.
      checks = builtins.mapAttrs (system: flowChecks:
        builtins.listToAttrs (
          (map (name: { name = "flow-" + name; value = flowChecks.${name}; })
            (builtins.attrNames flowChecks))
          ++
          (map (name: { name = "mcp-" + name; value = mcp.checks.${system}.${name}; })
            (builtins.attrNames mcp.checks.${system}))
        )
      ) flow.checks;
    };
}

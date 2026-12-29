{
  description = "The Flow Nexus, its translator and its clients";

  inputs = {
    base.url = "github:LiGoldragon/build-base/a019d3d7daedec5f799fbd11ec85b432a36eb15a";
    logos-zero = {
      url = "github:LiGoldragon/logos-zero/750804a0b434367d558c5fd5ab0a198effc6ccd2";
      inputs.base.follows = "base";
    };
  };

  # Cargo.nix is generated from Cargo.lock and committed:
  #   nix run github:LiGoldragon/build-base#crate2nix -- generate
  outputs =
    { base, logos-zero, ... }:
    base.lib.workspaceOutputs {
      cargoNix = ./Cargo.nix;
      extraChecks =
        { pkgs, toolchain, ... }:
        {
          # Each committed generation is what its Logos generates.
          generated = pkgs.runCommand "flow-generated" { } ''
            export XDG_CONFIG_HOME=${./checks/configuration}
            for source in ${./crates}/*/logos/*.logos; do
              crate="$(dirname "$(dirname "$source")")"
              ${
                logos-zero.packages.${pkgs.stdenv.hostPlatform.system}.default
              }/bin/logos-zero "Generate.{ [ $source ] $TMPDIR }" | grep '^Generated'
              cmp "$TMPDIR/$(basename "$source" .logos).rs" "$crate/src/generated/$(basename "$source" .logos).rs"
            done
            touch "$out"
          '';
          fmt = pkgs.runCommand "flow-fmt" { nativeBuildInputs = [ toolchain ]; } ''
            export HOME="$TMPDIR"
            cd ${./.}
            cargo fmt --all --check
            touch "$out"
          '';
        };
    };
}

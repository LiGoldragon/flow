{
  description = "Typed durable Flow Nexus and clients, with the ordinary and meta Signal contracts, built as one Cargo workspace.";

  inputs = {
    # The build base: nixpkgs, the Rust toolchain and the per-crate
    # machinery, shared with every repository on it, so a crate at one
    # version and feature set has one store path across them.
    base.url = "git+https://github.com/LiGoldragon/build-base?ref=refs/heads/main&rev=a019d3d7daedec5f799fbd11ec85b432a36eb15a";
    # The Curriculum the capsule runs its own Curriculum Nexus from. Flow
    # speaks to it through signal-curriculum-nexus, the wire contract both
    # compile.
    curriculum = {
      url = "github:LiGoldragon/Curriculum";
      flake = false;
    };
    curriculum-state-field = {
      url = "github:LiGoldragon/field-belief";
      flake = false;
    };
    # The shared Place every Nexus starts in and nexus-configure, the tool
    # that compiles it into the place file the Nexus reads at start. Its
    # revision is the one Cargo.lock locks (checks.translator-pin), and it is
    # built on Flow's build base, so its crates are Flow's.
    translator = {
      url = "github:LiGoldragon/translator/0e51dd8e0cace82357cec56c0095c673727f757f";
      inputs.base.follows = "base";
    };
    # The accepted 0.53.2 Flow, built by its own flake, whose Memory the
    # predecessor-writer check opens with this Flow and must see refused. The
    # lock holds its commit, f7d2336, and the flake refuses any other
    # (predecessorRevision below).
    migration-predecessor.url = "github:LiGoldragon/flow";
  };

  # Every crate, third-party or member, is one buildRustCrate derivation.
  # Cargo.nix, and flow/nix/curriculum/Cargo.nix for the pinned Curriculum, are
  # generated from their Cargo.lock by the build base's crate2nix and
  # committed, so evaluation imports no derivation. After editing a
  # Cargo.toml or Cargo.lock:
  #   nix run github:LiGoldragon/build-base#crate2nix -- generate
  outputs =
    {
      self,
      base,
      curriculum,
      curriculum-state-field,
      translator,
      migration-predecessor,
    }:
    let
      lib = base.inputs.nixpkgs.lib;
      version = "0.94.10";
      forSystems = function: lib.genAttrs base.lib.systems function;
      # The revision the process checks bind their binaries to, given to the
      # test at run time: the committed revision, or the dirty one a working
      # tree has. No build reads it, so a commit rebuilds only what it changed.
      sourceRevision = self.rev or self.dirtyRev or "unpublished";
      # The accepted 0.53.2 revision the predecessor-writer check names; a
      # lock that moved migration-predecessor elsewhere fails evaluation.
      predecessorRevision =
        assert lib.assertMsg (migration-predecessor.rev == "f7d2336a7380206728cbd5aef2ebb3656d0cfd87")
          "migration-predecessor must stay locked at the accepted 0.53.2, f7d2336a7380206728cbd5aef2ebb3656d0cfd87";
        migration-predecessor.rev;
      # The accepted 0.53.2's Cargo.lock takes sema 51d7927 from the sema
      # repository, which no longer holds that commit; the memory repository
      # holds it, the same tree, so the same store path. The predecessor's
      # own outputs are evaluated from its own flake.nix with the inputs its
      # lock holds, its crane library fetching that one checkout from memory.
      # Every derivation is the one the original names.
      relocatedCheckout = {
        locked = "https://github.com/LiGoldragon/sema";
        fetched = "https://github.com/LiGoldragon/memory";
      };
      migrationPredecessorOutputs =
        let
          predecessorInputs = migration-predecessor.inputs;
          relocatingCrane = predecessorInputs.crane // {
            mkLib =
              pkgs:
              (predecessorInputs.crane.mkLib pkgs).overrideScope (
                final: previous: {
                  downloadCargoPackageFromGit =
                    arguments:
                    let
                      checkout = previous.downloadCargoPackageFromGit arguments;
                    in
                    if arguments.git == relocatedCheckout.locked then
                      checkout.overrideAttrs (old: {
                        src = builtins.fetchGit {
                          url = relocatedCheckout.fetched;
                          inherit (arguments) rev;
                          allRefs = true;
                          submodules = true;
                        };
                      })
                    else
                      checkout;
                }
              );
          };
          outputs = (import "${migration-predecessor}/flake.nix").outputs (
            predecessorInputs
            // {
              self = migration-predecessor // outputs;
              crane = relocatingCrane;
            }
          );
        in
        outputs;
      mkContext =
        system:
        let
          context = base.lib.contexts.${system};
          inherit (context) pkgs toolchain;
          adapterDrv = pkgs.runCommand "flow-opencode-adapter-${version}" { } ''
            mkdir -p "$out/libexec/flow-opencode-adapter" "$out/bin"
            cp -r ${./flow/launcher/opencode}/. "$out/libexec/flow-opencode-adapter/"
            cat > "$out/bin/flow-opencode-adapter" <<EOF
#!${pkgs.runtimeShell}
exec ${pkgs.nodejs}/bin/node "$out/libexec/flow-opencode-adapter/adapter.mjs" "\$@"
EOF
            chmod +x "$out/bin/flow-opencode-adapter"
          '';
          # The base's workspace: each member's build and test build, and
          # checks.default, every check below with the base's cargo-nix. Each
          # member with tests is checked in its own environment, and the
          # frozen contract crates have no check.
          workspace = base.lib.workspace.${system} {
            cargoNix = ./Cargo.nix;
            memberChecks =
              { check, ... }:
              memberChecks
              // lib.genAttrs untested (_: null)
              # The two Signal contracts are each tested with every feature on.
              // lib.genAttrs contracts (name: check name contractFeatures);
            extraChecks =
              { doc, check, ... }:
              extraChecks
              // {
                # The base's rustdoc over each library, warnings denied; clippy
                # runs inside each member's test build.
                doc = pkgs.linkFarm "flow-doc" (
                  lib.mapAttrs (
                    name: features:
                    doc name features [
                      "-D"
                      "warnings"
                    ]
                  ) lintFeatures
                );
                # The tests of each Signal contract under its default feature
                # set alone.
                test-default = pkgs.linkFarm "flow-test-default" (
                  lib.genAttrs contracts (name: check name [ "default" ])
                );
              };
          };
          # The two Signal contracts, members of this workspace as they were
          # of their own, tested and documented under every feature.
          contracts = [
            "signal-flow"
            "meta-signal-flow"
          ];
          contractFeatures = [
            "default"
            "datom"
          ];
          members = removeAttrs workspace.packages [ "default" ];
          # The frozen pre-request-id contracts the memory upgrade reads.
          # They carry no tests; flow-nexus's tests exercise them.
          untested = [
            "flow-ethos-before-request-ids"
            "signal-flow-before-request-ids"
          ];
          # flow-ethos is tested in its datom form, the one its dependents
          # build and the one its tests are written for, over the datom
          # dependencies flow builds it with.
          flowEthosWithDatom = lib.findFirst (
            dependency: dependency.crateName == "flow-ethos"
          ) (throw "flow builds no flow-ethos") members.flow.dependencies;
          testBuilds = removeAttrs (workspace.tests // {
            flow-ethos = workspace.tests.flow-ethos.override {
              # The feature set flow already builds flow-ethos with, so the
              # test links that library rather than building another.
              features = flowEthosWithDatom.crateFeatures;
              inherit (flowEthosWithDatom) dependencies;
            };
          }) contracts;
          # Recovery runs the same test binaries with rustc, independently
          # of the project's ordinary clippy-driver test builds.
          behaviorBuilds = lib.mapAttrs (_: build:
            (build.override { useClippy = false; }).overrideAttrs (old: {
              preBuild = (old.preBuild or "") + ''
                EXTRA_RUSTC_FLAGS=
              '';
            })
          ) (removeAttrs testBuilds untested);
          behaviorChecks = lib.mapAttrs (
            name: tests: crateCheck name tests ((checkEnvironments.${name} or { }) // lib.optionalAttrs (name == "flow-nexus") {
              boundedCases = { seconds = 90; jobs = 6; };
            })
          ) behaviorBuilds;
          # The binaries of builds copied into one bin directory: the daemon,
          # flow-nexus-daemon, finds flow-hook beside its own resolved
          # executable.
          binaries =
            name: builds: attributes:
            pkgs.runCommand name attributes ''
              mkdir -p "$out/bin"
              ${lib.concatMapStrings (build: ''
                if [ -d ${build}/bin ]; then cp -L ${build}/bin/* "$out/bin/"; fi
              '') builds}
            '';
          # Runs every test binary of one member's test build from a copy of
          # its source, the directory cargo runs tests in, and compiles
          # nothing. A failing test fails the check, and so does a test build
          # that ran no test.
          crateCheck =
            name: tests: environment:
            pkgs.runCommand "check-${name}"
              {
                nativeBuildInputs = environment.inputs or [ ];
                passthru = { inherit tests; };
              }
              ''
                set -o pipefail
                cp -r ${tests.src} "$NIX_BUILD_TOP/source"
                chmod -R u+w "$NIX_BUILD_TOP/source"
                # The test binaries run from one directory, as cargo leaves
                # them in target/<profile>/, beside the CLIs a test drives.
                binaries="$NIX_BUILD_TOP/binaries"
                mkdir "$binaries"
                ${lib.concatMapStrings (path: ''
                  ln -s ${path} "$binaries/"
                '') (environment.beside or [ ])}
                cd "$NIX_BUILD_TOP/source"
                ${if environment ? boundedCases then ''
                  ${pkgs.python3}/bin/python3 ${./flow/nix/test-bounded-runner.py} ${./flow/nix/bounded-tests.py}
                  cases=()
                  for test in ${tests}/tests/*; do
                    cp "$test" "$binaries/"
                    cases+=("$binaries/$(basename "$test")")
                  done
                  ${pkgs.python3}/bin/python3 ${./flow/nix/bounded-tests.py} \
                    --seconds ${toString environment.boundedCases.seconds} \
                    --jobs ${toString environment.boundedCases.jobs} "''${cases[@]}" | tee "$out"
                '' else ''
                passed=0
                ignored=0
                for test in ${tests}/tests/*; do
                  cp "$test" "$binaries/"
                  "$binaries/$(basename "$test")" 2>&1 | tee "$NIX_BUILD_TOP/test.log"
                  result=$(grep -E '^test result: ok\.' "$NIX_BUILD_TOP/test.log" | tail -n 1)
                  passed=$((passed + $(echo "$result" | sed -E 's/.* ([0-9]+) passed.*/\1/')))
                  ignored=$((ignored + $(echo "$result" | sed -E 's/.* ([0-9]+) ignored.*/\1/')))
                done
                if [ "$passed" -eq 0 ]; then
                  echo "${name}: no test ran" >&2
                  exit 1
                fi
                echo "${name}: $passed passed, $ignored ignored" | tee "$out"
                ''}
              '';
          checkEnvironments = {
            # The approval pipeline's and the handover archive's tests read a
            # real git repository, one holds a pipe in a session of its own
            # (setsid), and two drive the flow and flow-meta CLIs.
            flow-nexus = {
              inputs = [
                pkgs.git
                pkgs.util-linux
              ];
              beside = [
                "${members.flow}/bin/flow"
                "${members.flow-meta}/bin/flow-meta"
              ];
            };
          };
          memberChecks = lib.mapAttrs (
            name: tests: crateCheck name tests (checkEnvironments.${name} or { })
          ) (removeAttrs testBuilds untested);
          # The one test binary of a test build that lists the named test,
          # ignored ones included; the shell variable it is bound to.
          findTest = variable: tests: testName: ''
            ${variable}=
            for candidate in ${tests}/tests/*; do
              if "$candidate" --list --ignored 2>/dev/null | grep -qFx "${testName}: test"; then
                if [ -n "''$${variable}" ]; then
                  echo "${testName} is listed by more than one test binary" >&2
                  exit 1
                fi
                ${variable}=$candidate
              fi
            done
            if [ -z "''$${variable}" ]; then
              echo "no test binary lists ${testName}" >&2
              exit 1
            fi
          '';
          # One ignored test of the flow-nexus test build, run exactly once
          # with the given environment from a copy of the source.
          processCheck =
            processCheckWith (testName: findTest "binary" testBuilds.flow-nexus testName);
          processCheckWith =
            selectTest:
            name: testName: environment:
            pkgs.runCommand "flow-${name}"
              {
                nativeBuildInputs = [
                  pkgs.git
                  pkgs.util-linux
                ];
              }
              ''
                set -o pipefail
                cp -r ${testBuilds.flow-nexus.src} "$NIX_BUILD_TOP/source"
                chmod -R u+w "$NIX_BUILD_TOP/source"
                cd "$NIX_BUILD_TOP/source"
                ${selectTest testName}
                ${environment}
                "$binary" --exact ${testName} --ignored --nocapture 2>&1 | tee "$NIX_BUILD_TOP/${name}.log"
                ran=$(grep -cF "test ${testName} ... ok" "$NIX_BUILD_TOP/${name}.log" || true)
                if [ "$ran" -ne 1 ]; then
                  echo "${testName} ran $ran times; it must run once" >&2
                  exit 1
                fi
                cp "$NIX_BUILD_TOP/${name}.log" "$out"
              '';
          # The members that have binaries.
          commands = {
            inherit (members) flow flow-mcp flow-meta flow-nexus;
          };
          workspaceBinaries = binaries "flow-workspace-${version}" (lib.attrValues commands) { };
          # The feature sets each member is linted and documented under: every
          # member as its dependents build it, flow-ethos in its datom form.
          lintFeatures =
            lib.genAttrs (lib.attrNames workspace.tests) (_: [ "default" ])
            // lib.genAttrs contracts (_: contractFeatures)
            // {
              flow-ethos = [
                "default"
                "datom"
              ];
            };
          # The Rust text alone, for the checks that read it and compile
          # nothing.
          rustSource = lib.cleanSourceWith {
            src = ./.;
            filter =
              path: type:
              (type == "directory")
              || (lib.hasSuffix ".rs" path)
              || (baseNameOf path == "Cargo.toml")
              || (baseNameOf path == "Cargo.lock");
          };
          # The two trait laws are read off the Rust text, so their check
          # needs every `.rs` file plus the shell the check itself is written
          # in.
          lawSource = lib.cleanSourceWith {
            src = ./flow;
            filter =
              path: type:
              (type == "directory")
              || (type == "regular" && lib.hasSuffix ".rs" path)
              || (type == "regular" && lib.hasSuffix ".sh" path);
          };
          # The accepted 0.53.2 Flow, built by its own flake, whose Memory
          # the predecessor-writer check opens with this Flow. The pinned
          # package writes the store; this Flow converts none.
          migrationRoot = "/tmp/flow-request-id-migration-intermediate";
          # The one ignored test the predecessor-writer check selects and runs.
          predecessorWitnessTest = "store::tests::a_store_the_real_predecessor_wrote_is_refused_and_left_byte_for_byte";
          migrationPredecessorPackage =
            (migrationPredecessorOutputs.lib.${system}.mkFlowPackage {
              defaultConfiguration = {
                sourceRoot = "${migrationRoot}/source";
                runtimeDirectory = "${migrationRoot}/runtime";
                stableCodex = {
                  clientPath = "${migrationRoot}/bin/codex-stable";
                  home = "${migrationRoot}/codex-stable";
                  controlSocketPath = "${migrationRoot}/runtime/stable.sock";
                  roster = [ "migration-stable" ];
                };
                nextCodex = {
                  clientPath = "${migrationRoot}/bin/codex-next";
                  home = "${migrationRoot}/codex-next";
                  controlSocketPath = "${migrationRoot}/runtime/next.sock";
                  roster = [ "migration-next" ];
                };
                harnessProfiles = [
                  {
                    harnessKind = "Codex";
                    commandSigils = [ "/" ];
                    interruptKeys = [ "esc" ];
                    submitKeys = [ ];
                  }
                ];
                metaAspects = [ "Mind" ];
                presentationPrompt = null;
              };
            }).overrideAttrs
              (old: {
                nativeCheckInputs = (old.nativeCheckInputs or [ ]) ++ [ pkgs.util-linux ];
              });
          migrationPredecessorFixture = migrationPredecessorPackage.overrideAttrs (old: {
            pname = "flow-configured-request-id-predecessor-fixture";
            nativeCheckInputs = (old.nativeCheckInputs or [ ]) ++ [ pkgs.inotify-tools ];
            postPatch = (old.postPatch or "") + ''
              cp ${./flow/crates/flow-nexus/src/store/request_id_predecessor_fixture.rs} \
                crates/flow-nexus/src/store/request_id_predecessor_fixture.rs
              cat >> crates/flow-nexus/src/store.rs <<'RUST'

              #[cfg(test)]
              #[path = "store/request_id_predecessor_fixture.rs"]
              mod request_id_predecessor_fixture;
              RUST
            '';
            checkPhase = ''
              runHook preCheck
              export FLOW_PREDECESSOR_FIXTURE_OUT="$out/share/request-id-predecessor"
              fixture_home="$TMPDIR/predecessor-home"
              fixture_runtime="$TMPDIR/predecessor-runtime"
              mkdir -m 700 -p "$fixture_home" "$fixture_runtime" "$FLOW_PREDECESSOR_FIXTURE_OUT"
              # The predecessor's socket is awaited as the inotify event of its
              # name, watched before the predecessor starts; each read is
              # bounded, so a predecessor that never binds fails the check.
              coproc runtime_events {
                exec inotifywait -m -e create -e moved_to --format '%f' "$fixture_runtime" 2>&1
              }
              while IFS= read -r -t 60 line <&"''${runtime_events[0]}"; do
                [ "$line" = "Watches established." ] && break
              done
              HOME="$fixture_home" XDG_RUNTIME_DIR="$fixture_runtime" \
                target/release/flow-nexus \
                "{ «$fixture_runtime/flow.sock» «$fixture_runtime/flow-meta.sock» «$FLOW_PREDECESSOR_FIXTURE_OUT/flow.sema» None }" &
              predecessor_pid=$!
              while IFS= read -r -t 60 name <&"''${runtime_events[0]}"; do
                [ "$name" = flow.sock ] && break
              done
              kill "$runtime_events_PID"
              if ! test -S "$fixture_runtime/flow.sock"; then
                echo "the exact predecessor never opened its socket" >&2
                kill -TERM "$predecessor_pid" 2>/dev/null || true
                wait "$predecessor_pid" || true
                exit 1
              fi
              kill -TERM "$predecessor_pid"
              wait "$predecessor_pid"
              cargoWithProfile test -p flow-nexus --lib \
                store::request_id_predecessor_fixture::writes_nonempty_request_id_predecessor_memory \
                -- --exact --ignored
              test -s "$FLOW_PREDECESSOR_FIXTURE_OUT/flow.sema"
              test -s "$FLOW_PREDECESSOR_FIXTURE_OUT/fixture.ids"
              runHook postCheck
            '';
          });
          # The checks beyond each member's, which join checks.default.
          extraChecks = {
            hermes-adapter = pkgs.runCommand "flow-hermes-adapter-contract" {
              nativeBuildInputs = [ pkgs.nodejs ];
            } ''
              node --test ${./flow/hermes}/*.test.mjs
              touch "$out"
            '';
            # flow/nix/curriculum/Cargo.nix is what the base's crate2nix generates
            # from the pinned Curriculum, as cargo-nix proves Cargo.nix.
            curriculum-cargo-nix = context.cargoNixCheck {
              source = curriculum;
              cargoNix = ./flow/nix/curriculum/Cargo.nix;
              crateHashes = ./flow/nix/curriculum/crate-hashes.json;
            };
            curriculum-state-process =
              processCheck "curriculum-state-process"
                "tests::curriculum::the_paired_curriculum_serves_state_on_demand_outside_every_startup"
                ''
                  export FLOW_STATE_CURRICULUM_BIN="${curriculumCrates.rootCrate.build}/bin/curriculum-nexus"
                  export FLOW_STATE_FIELD_SOURCE="${curriculum-state-field}"
                  export FLOW_STATE_FIELD_REVISION="${curriculum-state-field.rev}"
                  export FLOW_STATE_REFRESH_PROGRAM="${pkgs.coreutils}/bin/true"
                '';
            fmt = pkgs.runCommand "flow-fmt" { nativeBuildInputs = [ toolchain ]; } ''
              cp -r ${rustSource} source
              chmod -R u+w source
              cd source
              export CARGO_HOME="$NIX_BUILD_TOP/cargo-home"
              cargo fmt --all --check
              touch "$out"
            '';
            # The capsule runner's own logic that runs no capsule: where a run
            # keeps its witnesses and what it copies there before teardown,
            # and its waits on their events (inotify, pidfd, a socket). The
            # tests run the workspace's own binaries, the package itself.
            capsule-witnesses =
              pkgs.runCommand "flow-capsule-witnesses"
                {
                  nativeBuildInputs = [
                    pkgs.babashka
                    pkgs.inotify-tools
                    pkgs.util-linux
                  ];
                }
                ''
                  bb ${./flow/capsule/flow-capsule-test.clj} ${./flow/capsule/flow-capsule.clj} ${workspaceBinaries} > result.txt \
                    || { cat result.txt; exit 1; }
                  cat result.txt
                  cp result.txt "$out"
                '';
            # `fn main()` is the only production free function, and every
            # production method lives in a trait.
            no-free-functions = pkgs.runCommand "flow-no-free-functions" { src = lawSource; } (
              builtins.readFile ./flow/checks/no-free-functions.sh
            );
            no-inherent-methods = pkgs.runCommand "flow-no-inherent-methods" { src = lawSource; } (
              builtins.readFile ./flow/checks/no-inherent-methods.sh
            );
            # A store the real accepted 0.53.2 Flow wrote (its own process
            # created it, its own production FlowStore filled it) is opened
            # by this Flow and refused as another Matrix format, before any
            # write: the store's bytes and its directory are unchanged. This
            # Flow converts no earlier store; the check witnesses the refusal
            # alone and claims no compatibility.
            predecessor-writer-refused =
              processCheckWith
                (testName: ''
                  binary=$(${pkgs.runtimeShell} ${./flow/checks/select-predecessor-writer-test.sh} \
                    ${lib.escapeShellArg testName} ${testBuilds.flow-nexus}/tests/*) || exit 1
                '')
                "predecessor-writer-refused"
                predecessorWitnessTest
                ''
                  export FLOW_PREDECESSOR_WITNESS_STORE="${migrationPredecessorFixture}/share/request-id-predecessor"
                  export FLOW_PREDECESSOR_WITNESS_REV="${predecessorRevision}"
                  sha256sum "$FLOW_PREDECESSOR_WITNESS_STORE/flow.sema"
                '';
            predecessor-writer-selector = pkgs.runCommand "flow-predecessor-writer-selector" { } ''
              ${pkgs.runtimeShell} ${./flow/checks/select-predecessor-writer-test-contract.sh} \
                ${./flow/checks/select-predecessor-writer-test.sh} > "$out"
            '';
            # The controls of the predecessor-writer check, on the real test
            # binaries: a wrong test name selects nothing and fails, and the
            # witness run without its revision, or without its store, fails
            # on the missing input and never passes as skipped.
            predecessor-writer-controls = pkgs.runCommand "flow-predecessor-writer-controls" { } ''
              set -o pipefail
              select=${./flow/checks/select-predecessor-writer-test.sh}
              if ${pkgs.runtimeShell} "$select" ${lib.escapeShellArg "${predecessorWitnessTest}_absent"} \
                ${testBuilds.flow-nexus}/tests/* 2>"$NIX_BUILD_TOP/wrong-name.err"; then
                echo 'a wrong test name was selected' >&2
                exit 1
              fi
              grep -F 'no test binary lists' "$NIX_BUILD_TOP/wrong-name.err"
              binary=$(${pkgs.runtimeShell} "$select" ${lib.escapeShellArg predecessorWitnessTest} \
                ${testBuilds.flow-nexus}/tests/*) || exit 1
              cd "$NIX_BUILD_TOP"
              unset FLOW_PREDECESSOR_WITNESS_STORE FLOW_PREDECESSOR_WITNESS_REV
              if "$binary" --exact ${predecessorWitnessTest} --ignored >no-input.log 2>&1; then
                echo 'the witness passed with no input' >&2
                exit 1
              fi
              grep -F 'test ${predecessorWitnessTest} ... FAILED' no-input.log
              grep -F 'FLOW_PREDECESSOR_WITNESS_REV names' no-input.log
              if FLOW_PREDECESSOR_WITNESS_REV="${predecessorRevision}" \
                "$binary" --exact ${predecessorWitnessTest} --ignored >no-store.log 2>&1; then
                echo 'the witness passed with no store' >&2
                exit 1
              fi
              grep -F 'test ${predecessorWitnessTest} ... FAILED' no-store.log
              grep -F 'FLOW_PREDECESSOR_WITNESS_STORE names' no-store.log
              cat no-input.log no-store.log > "$out"
            '';
            # The translator Flow's flake builds nexus-configure from is the
            # one Cargo.lock locks for the Nexus.
            translator-pin = pkgs.runCommand "flow-translator-pin" { nativeBuildInputs = [ pkgs.gnugrep ]; } ''
              grep -F 'translator?rev=${translator.rev}#${translator.rev}' ${./Cargo.lock}
              touch "$out"
            '';
            # The request-id upgrade's immutable ordinary contract is
            # signal-flow b2adcb59f9f000b2cc5d5120a767fc8019d03c38 (0.76.0).
            # Flow holds it as the frozen path crate signal-flow-076, not as a
            # git pin: the contract source and every Rust file of its src/ are
            # the bytes of that revision, recorded here as sha256 digests of
            # its tree. A change to the frozen crate's contract fails here.
            #
            # The request-id upgrade's meta contract, meta-signal-flow 0.111.0
            # (db949d7f790db21f20db7222e5206a53b8bed1e6), is not in this build,
            # so nothing is checked for it: Flow's meta contract is the
            # meta-signal-flow path crate, and incumbent-meta (0.109.1) holds
            # the incumbent's older one, which is not that revision.
            flow-request-id-immutable-contract-pins =
              pkgs.runCommand "flow-request-id-immutable-contract-pins" { nativeBuildInputs = [ pkgs.coreutils ]; }
                ''
                  cd ${./flow/crates/signal-flow-076}
                  sha256sum --check --strict <<'DIGESTS'
                  29fadbdf0be0eb036b33a04478025de33d7d164b11555d4789a7ea8e4f8a55cf  ethos/signal.ethos
                  80747843fee0897a5fee0bda874b37af70bf03269defbcc36bb89e3165cb48cf  src/lib.rs
                  6ef4f0a1865682012e7fca6cedcb1670e0be1d6fc06cc82de7834f02c22201c0  src/generated/mod.rs
                  e70c45b84a9cf0ef29c9fbe72c5c109438015fead7d5fa1ad2c79cf5fe3c5d4a  src/generated/signal.rs
                  DIGESTS
                  test "$(find src -type f | wc -l)" = 3
                  touch "$out"
                '';

            opencode-tests = pkgs.runCommand "flow-opencode-tests" { nativeBuildInputs = [ pkgs.nodejs ]; } ''
              mkdir -p checks launcher
              cp -r ${./flow/checks/opencode} checks/opencode
              ln -s ${adapterDrv}/libexec/flow-opencode-adapter launcher/opencode
              export FLOW_OPENCODE_ADAPTER=${adapterDrv}/bin/flow-opencode-adapter
              node --test checks/opencode/*.test.mjs
              touch "$out"
            '';

          };
          # The pinned Curriculum, built per crate on the same base.
          curriculumCrates = import ./flow/nix/curriculum/Cargo.nix {
            inherit pkgs;
            inherit (context) buildRustCrateForPkgs;
            defaultCrateOverrides = context.crateOverrides // {
              curriculum =
                attributes: (context.crateOverrides.curriculum or (_: { })) attributes // { src = curriculum; };
            };
            rootFeatures = [
              "default"
              "datom"
            ];
          };
        in
        {
          inherit
            pkgs
            toolchain
            workspace
            members
            commands
            testBuilds
            behaviorBuilds
            behaviorChecks
            findTest
            binaries
            crateCheck
            processCheck
            checkEnvironments
            memberChecks
            workspaceBinaries
            lintFeatures
            rustSource
            lawSource
            adapterDrv
            ;
          crate2nix = context.crate2nix;
          curriculum = curriculumCrates.rootCrate.build;
        };
    in
    {
      packages = forSystems (
        system:
        let
          context = mkContext system;
          pkgs = context.pkgs;
        in
        context.members
        // {
          # Flow, built once: its binaries hold no configuration. The
          # daemon reads its place from its place file at start, and a new
          # memory is configured by replaying the configuration through
          # flow-meta; the place file is its own derivation
          # (translator's lib.<system>.mkPlaceFile).
          default = context.workspaceBinaries;
          # translator's nexus-configure, built as this flake's own crates are
          # (its base follows Flow's): the one tool that compiles a place
          # written in datom into the place file the Nexus and its clients
          # read, which a deployment runs where it knows the runtime directory.
          nexus-configure = translator.packages.${system}.nexus-configure;
          flow-hermes-adapter = pkgs.writeShellScriptBin "flow-hermes-adapter" ''
            exec ${pkgs.nodejs}/bin/node ${./flow/hermes}/adapter.mjs "$@"
          '';
          # The flow-nexus library test executable, from its test build, so a
          # test kept out of every check (one that needs a store no repository
          # holds, named at run time) can be run by name where a build runs.
          store-proof = pkgs.runCommand "flow-nexus-store-proof" { } ''
            ${context.findTest "binary" context.behaviorBuilds.flow-nexus
              "tests::takeover_of_disposable_store_snapshot_preserves_queues_without_native_sources"
            }
            mkdir -p "$out/bin"
            cp "$binary" "$out/bin/flow-nexus-store-proof"
          '';
          # The Curriculum Nexus and CLI of the Curriculum revision Flow
          # pins, as the capsule runs them.
          curriculum = context.curriculum;
          flow-opencode-adapter = context.adapterDrv;
          # The capsule test: a Babashka script and the Configure datoms it
          # applies, kept side by side, with the Curriculum it runs. It is
          # given the flow package to run. Its waits answer events through
          # inotifywait (inotify) and util-linux's waitpid (pidfd), named
          # to it by its launcher.
          flow-capsule = pkgs.runCommand "flow-capsule" { } ''
            mkdir -p "$out/libexec/flow-capsule" "$out/bin"
            ln -s ${self.packages.${system}.curriculum} "$out/libexec/flow-capsule/curriculum"
            {
              echo "#!${pkgs.babashka}/bin/bb"
              cat ${./flow/capsule/flow-capsule.clj}
            } > "$out/libexec/flow-capsule/flow-capsule"
            chmod +x "$out/libexec/flow-capsule/flow-capsule"
            cp ${./flow/crates/flow-nexus/capsule/configure.datom} "$out/libexec/flow-capsule/configure.datom"
            {
              echo "#!${pkgs.runtimeShell}"
              echo "export FLOW_CAPSULE_INOTIFYWAIT=${pkgs.inotify-tools}/bin/inotifywait"
              echo "export FLOW_CAPSULE_WAITPID=${lib.getExe' pkgs.util-linux "waitpid"}"
              echo "export FLOW_CAPSULE_NEXUS_CONFIGURE=${translator.packages.${system}.nexus-configure}/bin/nexus-configure"
              echo "exec $out/libexec/flow-capsule/flow-capsule \"\$@\""
            } > "$out/bin/flow-capsule"
            chmod +x "$out/bin/flow-capsule"
          '';
        }
      );

      apps = forSystems (system: {
        flow-capsule = {
          type = "app";
          program = "${self.packages.${system}.flow-capsule}/bin/flow-capsule";
        };
      });

      # Every check, the base's cargo-nix with the ones above; checks.default
      # is all of them, so a green default is the whole gate.
      checks = forSystems (system: (mkContext system).workspace.checks);

      # The Director's recovery-specific gate; the ordinary project checks
      # above remain intact. The restricted snapshot proof is run separately
      # by the store owner with packages.store-proof, never copied into Nix.
      recoveryChecks = forSystems (system:
        let c = mkContext system; in c.behaviorChecks // {
          inherit (c.workspace.checks) cargo-nix flow-request-id-immutable-contract-pins
            no-free-functions no-inherent-methods;
        });
      recoveryLint = forSystems (system: (mkContext system).testBuilds.flow-nexus);

      devShells = forSystems (
        system:
        let
          context = mkContext system;
        in
        {
          default = context.pkgs.mkShell {
            packages = [
              context.toolchain
              context.crate2nix
              context.pkgs.jujutsu
              context.pkgs.nix
            ];
          };
        }
      );
    };
}

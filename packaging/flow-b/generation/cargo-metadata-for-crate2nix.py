#!/usr/bin/env python3
"""Supply crate2nix 0.15 the exact two path versions Cargo already resolved."""
import json
import os
from pathlib import Path
import subprocess
import sys

cargo = os.environ["REAL_CARGO"]
args = sys.argv[1:]
if args[:1] != ["metadata"]:
    os.execv(cargo, [cargo, *args])
if "--locked" not in args:
    raise SystemExit("refusing unlocked Cargo metadata")

graph = json.loads(subprocess.check_output([cargo, *args]))
workspace = Path(graph["workspace_root"])
packages = {package["id"]: package for package in graph["packages"]}
members = [packages[key] for key in graph["workspace_members"]]
(nexus,) = [item for item in members if item["name"] == "flow-nexus" and item["version"] == "0.72.6"]
(node,) = [item for item in graph["resolve"]["nodes"] if item["id"] == nexus["id"]]

# crate2nix 0.15 joins by crate name, requirement and optional source URL,
# overlooking the alias and filesystem path. For these two wildcard path
# declarations, take the exact version from the locked node with that alias.
# The resolved IDs, sources, features, target kinds and authored files stay intact.
for alias, rename, relative, version in (
    ("signal_flow", None, "signal-flow", "0.79.0"),
    ("signal_flow_076", "signal-flow-076", "ordinary-076", "0.76.0"),
):
    expected = workspace.parent / relative
    (declaration,) = [item for item in nexus["dependencies"]
                      if item["name"] == "signal-flow" and item["rename"] == rename
                      and item["kind"] is None and item["target"] is None]
    (edge,) = [item for item in node["deps"] if item["name"] == alias]
    package = packages[edge["pkg"]]
    if (declaration["req"] != "*" or declaration["source"] is not None
            or Path(declaration["path"]) != expected
            or edge["dep_kinds"] != [{"kind": None, "target": None}]
            or package["name"] != "signal-flow" or package["version"] != version
            or package["source"] is not None
            or Path(package["manifest_path"]) != expected / "Cargo.toml"):
        raise SystemExit(f"unexpected resolved edge: {alias}")
    declaration["req"] = "=" + version

json.dump(graph, sys.stdout)
print()

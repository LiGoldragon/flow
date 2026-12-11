//! The Operation and Startup roots are generated from their Ethos files by
//! ethos-zero; committed modules must equal fresh generation.

use ethos_zero::{
    Actualizing, Assembling, DigestBinding, File, Generating, Module, Nexus, Potential, Source,
};

/// The seven Libraries, generated together: they import one another's names.
const LIBRARIES: [&str; 7] = [
    "operation",
    "startup",
    "starter",
    "send_tool",
    "turn_ledger",
    "overriding",
    "transitions",
];

/// The Libraries whose names `lib.rs` re-exports at the crate root.
const REEXPORTED_AT_ROOT: [&str; 4] = ["operation", "starter", "overriding", "transitions"];

/// The Matrix and the Emission carry no digest and are generated alone.
const ALONE: [&str; 2] = ["memory", "emission"];

fn binding(stem: &str, namespace: &str, digest: &str) -> DigestBinding {
    DigestBinding {
        stem: stem.to_owned(),
        namespace: Source::try_from(namespace).expect("namespace"),
        digest: Source::try_from(digest).expect("digest path"),
    }
}

fn read(root: &std::path::Path, name: &str) -> File {
    let source_path = format!("ethos/{name}.ethos");
    println!("cargo:rerun-if-changed={source_path}");
    println!("cargo:rerun-if-changed=src/generated/{name}.rs");
    let source = std::fs::read_to_string(root.join(&source_path)).expect("source");
    Potential::<File>::from(source)
        .actualize()
        .unwrap_or_else(|_| panic!("read {name}"))
}

fn assert_committed(root: &std::path::Path, name: &str, generated: &str) {
    let generated_path = format!("src/generated/{name}.rs");
    assert_eq!(
        generated,
        std::fs::read_to_string(root.join(&generated_path)).expect("generated"),
        "{generated_path} is stale; regenerate it from ethos/{name}.ethos"
    );
}

fn main() {
    let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("manifest"));
    let mut bindings = Vec::new();
    for name in LIBRARIES {
        bindings.push(binding(
            name,
            &format!(":crate:generated:{name}"),
            &format!(":crate:generated:{name}"),
        ));
        if REEXPORTED_AT_ROOT.contains(&name) {
            bindings.push(binding(name, ":crate", &format!(":crate:generated:{name}")));
        }
    }
    let modules = LIBRARIES
        .into_iter()
        .map(|name| Module {
            stem: name.to_owned(),
            file: read(&root, name),
        })
        .collect();
    let assembled = Nexus {
        modules,
        beside: Vec::new(),
    }
    .assemble_in(&bindings)
    .expect("assemble the Flow Nexus Libraries");
    for module in assembled {
        assert_committed(&root, &module.stem, &module.rust);
    }
    for name in ALONE {
        let generated = read(&root, name)
            .generate()
            .unwrap_or_else(|_| panic!("generate {name}"));
        assert_committed(&root, name, &generated.rust);
    }
}

use ethos_zero::{Actualizing, Assembling, DigestBinding, File, Module, Nexus, Potential, Source};

/// A binding of one file's names to a namespace and its own digest to a path.
fn binding(stem: &str, namespace: &str, digest: &str) -> DigestBinding {
    DigestBinding {
        stem: stem.to_owned(),
        namespace: Source::try_from(namespace).expect("namespace"),
        digest: Source::try_from(digest).expect("digest path"),
    }
}

/// Library, delivery and message are generated together, so the cycle
/// between library and delivery has one digest and message composes it.
fn main() {
    let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("manifest"));
    let stems = ["library", "delivery", "message"];
    let mut modules = Vec::new();
    for name in stems {
        let source_path = format!("ethos/{name}.ethos");
        let generated_path = format!("src/generated/{name}.rs");
        println!("cargo:rerun-if-changed={source_path}");
        println!("cargo:rerun-if-changed={generated_path}");
        let source = std::fs::read_to_string(root.join(source_path)).expect("source");
        let file = Potential::<File>::from(source)
            .actualize()
            .expect("read Library");
        modules.push(Module {
            stem: name.to_owned(),
            file,
        });
    }
    let bindings = [
        binding("library", ":crate", ":crate:generated:library"),
        binding("delivery", ":crate", ":crate:generated:delivery"),
        binding("message", ":crate:message", ":crate:generated:message"),
    ];
    let assembled = Nexus {
        modules,
        beside: Vec::new(),
    }
    .assemble_in(&bindings)
    .expect("assemble the Flow Ethos files");
    for module in assembled {
        let generated_path = format!("src/generated/{}.rs", module.stem);
        assert_eq!(
            module.rust,
            std::fs::read_to_string(root.join(generated_path)).expect("generated")
        );
    }
}

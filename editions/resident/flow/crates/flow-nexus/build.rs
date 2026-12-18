//! The Operation and Startup roots are generated from their Ethos files by
//! ethos-zero; committed modules must equal fresh generation.

use ethos_zero::{Actualizing, File, Generating, Potential};

fn main() {
    let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("manifest"));
    for name in [
        "operation",
        "startup",
        "starter",
        "send_tool",
        "memory",
        "emission",
        "turn_ledger",
        "overriding",
        "transitions",
    ] {
        let source_path = format!("ethos/{name}.ethos");
        let generated_path = format!("src/generated/{name}.rs");
        println!("cargo:rerun-if-changed={source_path}");
        println!("cargo:rerun-if-changed={generated_path}");
        let source = std::fs::read_to_string(root.join(&source_path)).expect("source");
        let file = Potential::<File>::from(source)
            .actualize()
            .unwrap_or_else(|_| panic!("read {name}"));
        let generated = file
            .generate()
            .unwrap_or_else(|_| panic!("generate {name}"));
        assert_eq!(
            generated,
            std::fs::read_to_string(root.join(&generated_path)).expect("generated"),
            "{generated_path} is stale; regenerate it from {source_path}"
        );
    }
    let source = "defaults/model-effort-choices.datom";
    println!("cargo:rerun-if-changed={source}");
    let text = std::fs::read_to_string(root.join(source)).expect("model effort seed");
    let mut budget = datom_codec::Budget {
        remaining: 65_536,
        reader: protos::ReaderBudget::try_from(65_536).expect("seed reader budget"),
        depth: 0,
        maximum_depth: 1_024,
    };
    let seed = datom_codec::Actualizing::actualize(
        &mut datom_codec::Potential::<Vec<meta_signal_flow::ModelEffortRange>>::from(text),
        &mut budget,
    )
    .expect("typed model effort seed");
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&seed).expect("archive model effort seed");
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("build output"));
    std::fs::write(out.join("model-effort-choices.signal"), &bytes)
        .expect("write model effort seed");
}

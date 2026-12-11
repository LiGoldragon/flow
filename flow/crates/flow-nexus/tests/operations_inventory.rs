//! The documented contract inventory must move with all callable roots.
//! Historical rows are pinned in the companion notes; the current rows
//! must match the source emitted from the current Ethos contracts.

use std::collections::BTreeSet;

const PUBLIC_INPUT: &str = include_str!("../../../../signal-flow/src/generated/signal.rs");
const META_INPUT: &str = include_str!("../../../../meta-signal-flow/src/generated/signal.rs");
const INVENTORY: &str = include_str!("../../../docs/operations-inventory.tsv");

fn enum_variants<'a>(source: &'a str, name: &str) -> BTreeSet<&'a str> {
    let marker = format!("pub enum {name} {{\n");
    let body = source
        .split_once(&marker)
        .unwrap_or_else(|| panic!("missing {name}"))
        .1
        .split_once("\n}")
        .expect("generated enum body")
        .0;
    body.lines()
        .filter_map(|line| {
            let provided = line.strip_prefix("    ")?;
            let name = provided.split(['(', ',']).next()?;
            name.starts_with(char::is_uppercase).then_some(name)
        })
        .collect()
}

#[test]
fn current_operations_match_the_documented_inventory() {
    let version = env!("CARGO_PKG_VERSION");
    for (transport, kind, source, syntax) in [
        ("public", "input", PUBLIC_INPUT, "Input"),
        ("meta", "input", META_INPUT, "Input"),
        (
            "meta",
            "configuration change",
            META_INPUT,
            "ConfigurationChange",
        ),
        ("meta", "removal", META_INPUT, "Removal"),
    ] {
        let mut described = BTreeSet::new();
        for row in INVENTORY.lines().skip(1) {
            let fields: Vec<_> = row.split('\t').collect();
            assert_eq!(fields.len(), 6, "malformed inventory row: {row}");
            if fields[0] != version || fields[1] != transport || fields[3] != kind {
                continue;
            }
            assert!(!fields[4].is_empty());
            assert_eq!(fields[5], syntax);
            for name in fields[2].split('|') {
                assert!(described.insert(name), "duplicate inventory root {name}");
            }
        }
        assert_eq!(
            described,
            enum_variants(source, syntax),
            "{version} {transport} {kind}: update the inventory with the contract"
        );
    }
}

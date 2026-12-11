use ethos_zero::{Actualizing, File, Generating, Potential};
use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    let mut projection = String::new();
    for name in ["ordinary", "meta"] {
        let path = format!("ethos/{name}.ethos");
        println!("cargo:rerun-if-changed={path}");
        let source = fs::read_to_string(&path).expect("authored ingress contract");
        let file = Potential::<File>::from(source)
            .actualize()
            .expect("read ingress contract");
        let generated = file.generate().expect("generate ingress contract");
        projection.push_str(&format!("pub mod {name} {{\n{}\n}}\n", generated.rust));
    }
    fs::write(out.join("ingresses.rs"), projection).expect("write ingress projection");
}

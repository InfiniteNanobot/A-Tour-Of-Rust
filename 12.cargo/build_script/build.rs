use std::{env, fs, path::PathBuf};

fn main() {
    let output_dir = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let generated_file = output_dir.join("generated.rs");

    fs::write(
        &generated_file,
        "pub const BUILD_MESSAGE: &str = \"generated before compilation\";\n",
    )
    .expect("write generated source");

    // Re-run this script whenever its source changes.
    println!("cargo:rerun-if-changed=build.rs");
}

//! Assemble the editor page: `editor/index.html` with RAVET's web controls and
//! theme inlined at its `<!-- RAVET_CONTROLS -->` marker, as one page for
//! `ravet_plugin::Editor`.
use std::{env, fs, path::PathBuf};

fn main() {
    let source =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../editor/index.html");
    println!("cargo:rerun-if-changed={}", source.display());
    let template = fs::read_to_string(&source).expect("read editor/index.html");
    let page = ravet_surface::embed_web_controls(&template).expect(
        "editor/index.html needs exactly one RAVET_CONTROLS marker and must stay under 1 MiB",
    );
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("editor.html");
    fs::write(output, page).expect("write assembled editor page");
}

use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var_os("CARGO_FEATURE_PORTABLE").is_none() {
        return;
    }

    let dist = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../frontend/dist");
    println!("cargo:rerun-if-changed={}", dist.display());
    let entries = fs::read_dir(&dist).expect(
        "Portable build requires frontend/dist. Run trunk build --release in frontend first.",
    );
    let mut assets = Vec::new();
    for entry in entries {
        let entry = entry.expect("read frontend asset entry");
        if !entry
            .file_type()
            .expect("read frontend asset type")
            .is_file()
        {
            continue;
        }
        let name = entry
            .file_name()
            .into_string()
            .expect("frontend asset name must be UTF-8");
        if name.starts_with('.') {
            continue;
        }
        println!("cargo:rerun-if-changed={}", entry.path().display());
        assets.push(name);
    }
    assets.sort_unstable();
    assert!(
        assets.iter().any(|asset| asset == "index.html")
            && assets.iter().any(|asset| asset.ends_with(".wasm"))
            && assets.iter().any(|asset| asset.ends_with(".js"))
            && assets.iter().any(|asset| asset.ends_with(".css")),
        "Portable build requires a complete Trunk release bundle (index.html, WASM, JavaScript and CSS)."
    );

    let mut source = String::from("const ASSETS: &[(&str, &[u8])] = &[\n");
    for name in assets {
        source.push_str(&format!(
            "    ({name:?}, include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../frontend/dist/\", {name:?}))),\n"
        ));
    }
    source.push_str("];\n");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("embedded_assets.rs");
    fs::write(out, source).expect("write embedded frontend asset table");
}

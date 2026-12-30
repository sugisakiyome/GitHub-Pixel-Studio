use std::{env, fs, io::Write, path::PathBuf};

fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    encoder.write_all(bytes).expect("compress frontend asset");
    encoder.finish().expect("finish frontend asset compression")
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var_os("CARGO_FEATURE_EMBED").is_none() {
        return;
    }

    let dist = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../frontend/dist");
    println!("cargo:rerun-if-changed={}", dist.display());
    let entries = fs::read_dir(&dist).expect(
        "Embedded build requires frontend/dist. Run trunk build --release in frontend first.",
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
        "Embedded build requires a complete Trunk release bundle (index.html, WASM, JavaScript and CSS)."
    );

    let desktop = env::var_os("CARGO_FEATURE_DESKTOP").is_some();
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let compressed_dir = out_dir.join("compressed-assets");
    if desktop {
        fs::create_dir_all(&compressed_dir).expect("create compressed asset directory");
    }

    let mut source = String::from("const ASSETS: &[(&str, &[u8], bool)] = &[\n");
    for name in &assets {
        if desktop {
            let raw = fs::read(dist.join(name)).expect("read frontend asset");
            let compressed = gzip(&raw);
            let stored = if compressed.len() < raw.len() {
                compressed
            } else {
                raw
            };
            let gzipped = stored.starts_with(&[0x1f, 0x8b]);
            let target = compressed_dir.join(name);
            fs::write(&target, stored).expect("write compressed frontend asset");
            source.push_str(&format!(
                "    ({name:?}, include_bytes!(concat!(env!(\"OUT_DIR\"), \"/compressed-assets/\", {name:?})), {gzipped}),\n"
            ));
        } else {
            source.push_str(&format!(
                "    ({name:?}, include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../frontend/dist/\", {name:?})), false),\n"
            ));
        }
    }
    source.push_str("];\n");
    fs::write(out_dir.join("embedded_assets.rs"), source)
        .expect("write embedded frontend asset table");
}

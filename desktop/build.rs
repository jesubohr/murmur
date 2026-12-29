use std::{env, fs, path::Path};

fn copy_tree(source: &Path, destination: &Path) {
    println!("cargo:rerun-if-changed={}", source.display());
    fs::create_dir_all(destination).expect("Create runtime directory");
    for entry in fs::read_dir(source).expect("Fetch native binaries with tools/fetch_binaries.ps1")
    {
        let entry = entry.expect("Read runtime file");
        let target = destination.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("Stage runtime file");
        }
    }
}

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=icons/icon.ico");
    winresource::WindowsResource::new()
        .set_icon("icons/icon.ico")
        .compile()
        .expect("Compile Windows icon");
    let manifest = env::var("CARGO_MANIFEST_DIR").unwrap();
    let root = Path::new(&manifest);
    let out = env::var("OUT_DIR").unwrap();
    let profile = env::var("PROFILE").unwrap();
    let target = Path::new(&out)
        .ancestors()
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name == profile.as_str())
        })
        .expect("Cargo profile directory");
    for name in ["llama", "eloq", "transcribe", "kirinki"] {
        copy_tree(&root.join("resources").join(name), &target.join(name));
    }
    println!("cargo:rerun-if-changed=dml/DirectML.dll");
    fs::copy(root.join("dml/DirectML.dll"), target.join("DirectML.dll"))
        .expect("Stage DirectML runtime");
}

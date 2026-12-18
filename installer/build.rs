use std::path::Path;

fn main() {
    let exe = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/release/kecks-client.exe");
    println!("cargo:rerun-if-changed={}", exe.display());
    println!("cargo:rerun-if-changed=../assets/setup.rc");
    if !exe.exists() {
        panic!("Run `cargo build --release -p kecks-client` first, the installer embeds the finished app.");
    }
    println!("cargo:rustc-env=KECKS_EXE={}", exe.canonicalize().unwrap().display());
    embed_resource::compile("../assets/setup.rc", embed_resource::NONE).manifest_required().unwrap();
}

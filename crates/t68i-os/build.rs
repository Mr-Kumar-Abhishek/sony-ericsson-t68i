use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let workspace_root = manifest_dir.parent().unwrap().parent().unwrap();

    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    let ld_name = if target_arch == "arm" {
        "linker/armv4t_ericsson.ld"
    } else {
        "linker/aarch64.ld"
    };
    let ld_script = workspace_root.join(ld_name);

    println!("cargo:rerun-if-changed={}", ld_script.display());

    if target_os == "none" {
        println!("cargo:rustc-link-arg-bin=t68i-os=-T{}", ld_script.display());
        println!("cargo:rustc-link-arg-bin=t68i-os=--gc-sections");
        println!("cargo:rustc-link-arg-bin=t68i-os=--build-id=none");
    } else {
        println!("cargo:rustc-link-arg-bin=t68i-os=-nostdlib");
        println!("cargo:rustc-link-arg-bin=t68i-os=-static");
        println!("cargo:rustc-link-arg-bin=t68i-os=-no-pie");
        println!("cargo:rustc-link-arg-bin=t68i-os=-T{}", ld_script.display());
        println!("cargo:rustc-link-arg-bin=t68i-os=-Wl,--gc-sections");
        println!("cargo:rustc-link-arg-bin=t68i-os=-Wl,--build-id=none");
    }
}

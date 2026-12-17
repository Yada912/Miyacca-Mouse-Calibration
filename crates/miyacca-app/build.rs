use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    println!("cargo:rerun-if-changed=../../assets/miyacca.ico");
    println!("cargo:rerun-if-changed=../../assets/miyacca.rc");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR set by cargo"));
    let res_file = out_dir.join("miyacca.res");
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    let compiled = if target_env == "msvc" {
        Command::new("rc")
            .args(["/nologo", "/fo"])
            .arg(&res_file)
            .arg("../../assets/miyacca.rc")
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    } else {
        Command::new("windres")
            .args([
                "../../assets/miyacca.rc",
                "-I",
                "../../assets",
                "-O",
                "coff",
                "-o",
            ])
            .arg(&res_file)
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    };

    if compiled && res_file.exists() {
        println!("cargo:rustc-link-arg={}", res_file.display());
    } else {
        println!("cargo:warning=Could not compile Windows icon resource (assets/miyacca.rc)");
    }
}

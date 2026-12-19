use std::{env, path::PathBuf, process::Command};

fn main() {
    for file in ["desktop.rc", "CartoLite.ico", "app.manifest"] {
        println!("cargo:rerun-if-changed={file}");
    }
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("desktop.res");
    let status = Command::new("rc.exe")
        .args(["/nologo", "/c65001", "/fo"])
        .arg(&output)
        .arg("desktop.rc")
        .status()
        .expect("Windows SDK resource compiler required");
    assert!(status.success(), "resource compilation failed");
    println!("cargo:rustc-link-arg={}", output.display());
    println!("cargo:rustc-link-arg=/MANIFEST:NO");
}

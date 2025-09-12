// build.rs: generate Rust bindings for DGFBaker.h using bindgen.
use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=./DGF-shim/*,./DGF-cpp/*,CMakeLists.txt");

    std::fs::create_dir("./build");
    std::process::Command::new("cmake")
        .args(&["..", "-DCMAKE_BUILD_TYPE=Debug"])
        .current_dir("build")
        .status()
        .expect("Failed to run cmake");

    std::process::Command::new("make")
        .current_dir("build")
        .status()
        .expect("Failed to run make");
    println!("recompiling!!!");
    println!("cargo:rustc-link-search=./dgfsdk-rs/build");
    println!("cargo:rustc-link-lib=static=DGFBaker");
    println!("cargo:rustc-link-lib=dylib=stdc++");  
}

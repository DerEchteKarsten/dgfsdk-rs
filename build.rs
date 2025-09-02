// build.rs: generate Rust bindings for DGFBaker.h using bindgen.
use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=shim/*");

    let mut cc_build = cc::Build::new();
    cc_build.cpp(true);
    cc_build.flag("-std=c++20");
    cc_build.include("DGF-SDK/DGFBaker/include");
    cc_build.include("DGF-SDK/DGFLib/");
    cc_build.include("shim");
    cc_build.file("shim/dgfbaker_shim.cpp");
    cc_build.out_dir("shim");
    cc_build.compile("dgfbakershim");
    // Cargo will link the resulting static lib automatically.

    println!("cargo:rustc-link-search=native=shim");
    println!("cargo:rustc-link-search=native=DGF-SDK/DGFBaker/build");
    println!("cargo:rustc-link-lib=static=dgfbakershim");
    println!("cargo:rustc-link-lib=static=DGFBaker");
}

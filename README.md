# dgfbaker-bindings

Rust FFI bindings for **DGFBaker.h** (DGF SDK), generated at build time with [`bindgen`].

## Layout

```
dgfbaker-rs/
├─ Cargo.toml
├─ build.rs
├─ src/
│  └─ lib.rs
└─ vendor/
   ├─ DGFBaker_include/  # DGFBaker public header(s)
   └─ DGFLib/            # DGF core headers (for includes)
```

## Build

```bash
cargo build
```

**Requirements**: clang/LLVM with C++ headers.

If the SDK requires linking to a prebuilt lib, edit `build.rs` (search for `rustc-link-`).

[`bindgen`]: https://crates.io/crates/bindgen

//! Generate the UniFFI JNI scaffolding and link Android's liblog for logcat.
//!
//! `uniffi_bindgen_kotlin_jni::generate_scaffolding()` reads this crate's UniFFI-exporting
//! dependencies (`search-core` behind its `uniffi` feature) and writes
//! `uniffi_bindgen_kotlin_jni.uniffi.rs` into `OUT_DIR` for every target,
//! because the host build also carries the generated exports for the Robolectric tests.
//!
//! `paranoid-android` reaches logcat through `ndk-sys` 0.5,
//!  whose `__android_log_*` FFI declarations carry no `#[link]` directive,
//!  and neither the Rust android target nor cargo-ndk requests `-llog`.
//!  liblog ships with the Android platform,
//!  so we ask the linker for it here (guarded to android targets,
//!  the host test build needs no logcat sink).
fn main() {
    // What:     `uniffi_bindgen_kotlin_jni::generate_scaffolding()` runs UniFFI's generator
    //           from this build script and writes the Rust scaffolding into `OUT_DIR` as
    //           `uniffi_bindgen_kotlin_jni.uniffi.rs`.
    // Why:      `src/lib.rs` includes that generated file so the JNI exports for
    //           `search-core`'s `SharedSearchIndex` are part of this library on host and Android.
    // Gotcha:   It reads Cargo's build-script environment (`CARGO_PKG_NAME`, `OUT_DIR`,
    //           `CARGO_CFG_FEATURE`, `TARGET`), so it only works from a `build.rs`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // generateScaffolding(); // write the generated JNI glue into the build output folder
    // ```
    uniffi_bindgen_kotlin_jni::generate_scaffolding();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        println!("cargo:rustc-link-lib=dylib=log");
    }
}

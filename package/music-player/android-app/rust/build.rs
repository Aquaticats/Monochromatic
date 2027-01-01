//! Generate the UniFFI JNI scaffolding,
//! write the decoder-stack identity from Cargo.lock,
//! and link Android's liblog for logcat.
//!
//! `uniffi_bindgen_kotlin_jni::generate_scaffolding()` reads this crate's UniFFI-exporting
//! dependencies (`search-core`,
//! `audio-file-facts`,
//! `theme-roles`,
//! `folder-rail`,
//! `license-notice-blocks`,
//! `play-queue` and `play-session`,
//! all behind their `uniffi` feature) and writes
//! `uniffi_bindgen_kotlin_jni.uniffi.rs` into `OUT_DIR` for every target,
//! because the host build also carries the generated exports for the Robolectric tests.
//!
//! `paranoid-android` reaches logcat through `ndk-sys` 0.5,
//!  whose `__android_log_*` FFI declarations carry no `#[link]` directive,
//!  and neither the Rust android target nor cargo-ndk requests `-llog`.
//!  liblog ships with the Android platform,
//!  so we ask the linker for it here (guarded to android targets,
//!  the host test build needs no logcat sink).

/// Shared lock-file hashing rule for the decoder-stack identity part.
/// What:
///     Includes the truepeak-core module so this app's build script hashes its own
///     Cargo.lock with the same rule desktop and the tests use.
/// Why:
///     Both apps must derive the decoder part identically from their resolved decoder versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as decoderLockHash from "../../truepeak-core/src/decoder_lock_hash.ts";
/// ```
#[path = "../../truepeak-core/src/decoder_lock_hash.rs"]
mod decoder_lock_hash;

/// Write `OUT_DIR/decoder_stack_id.rs` from this app's Cargo.lock decoder packages.
/// What:
///     Reads the package lock,
///     hashes only the embedded decoder packages,
///     and writes the constant the app includes as its decoder stack identity.
/// Why:
///     The build script runs when Cargo.lock changes,
///     so a decoder update changes the identity without a hand-written sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeDecoderStackId() {
///   const id = decoderStackIdFromLock(readFileSync("Cargo.lock", "utf8"));
///   writeFileSync(`${process.env.OUT_DIR}/decoder_stack_id.rs`, `pub const DECODER_STACK_ID: u64 = ${id}u64;`);
/// }
/// ```
fn write_decoder_stack_id() {
    // Rebuild when the lock or the shared hashing rule changes.
    println!("cargo:rerun-if-changed=Cargo.lock");
    println!("cargo:rerun-if-changed=../../truepeak-core/src/decoder_lock_hash.rs");
    // The manifest directory is this package's root containing Cargo.lock.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // Read the resolved dependency versions Cargo produced for this app.
    let lock_text = std::fs::read_to_string(root.join("Cargo.lock"))
        .expect("read Cargo.lock for the decoder stack identity");
    // Hash only the decoders' packages so unrelated crates do not change the identity.
    let id = decoder_lock_hash::decoder_stack_id_from_lock(&lock_text);
    // Cargo provides the build output folder for generated source.
    let out_dir = std::path::PathBuf::from(
        std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR for build scripts"),
    );
    // Emit a plain constant Rust code can include at compile time.
    let generated = format!("pub const DECODER_STACK_ID: u64 = {id}u64;\n");
    std::fs::write(out_dir.join("decoder_stack_id.rs"), generated)
        .expect("write decoder stack identity into OUT_DIR");
}

fn main() {
    // Produce the decoder part of the cache identity from Cargo.lock.
    write_decoder_stack_id();
    // What:     `uniffi_bindgen_kotlin_jni::generate_scaffolding()` runs UniFFI's generator
    //           from this build script and writes the Rust scaffolding into `OUT_DIR` as
    //           `uniffi_bindgen_kotlin_jni.uniffi.rs`.
    // Why:      `src/lib.rs` includes that generated file so the JNI exports for
    //           `search-core`'s `SharedSearchIndex`, the shared file facts, theme roles, folder rail and play queue are part of
    //           this library on host and Android.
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

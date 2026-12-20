//! What:
//! The program entry point that forwards to UniFFI's Kotlin generator for the JNI backend.
//! Why:
//! UniFFI expects each build to own a small bindgen binary,
//! and this crate is the music player's Android one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // main.ts
//! import { main } from 'uniffi-bindgen-kotlin-jni';
//! main();
//! ```

/// What:
/// `fn main()` is the entry point the operating system calls when the binary starts.
/// It returns `uniffi_bindgen_kotlin_jni::Result<()>`,
/// which is `anyhow::Result<()>`,
/// so Rust prints a failed generator error and exits nonzero.
/// Why:
/// The library's `main()` returns a result instead of ending the process itself,
/// and returning it keeps the error message and status without an `unwrap` panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function main(): Promise<void> {
///   await uniffiBindgenKotlinJniMain();
/// }
/// ```
fn main() -> uniffi_bindgen_kotlin_jni::Result<()> {
    // What:
    // `uniffi_bindgen_kotlin_jni::main()` is the library function that parses the
    // command line (`bindings` or `pipeline`) and runs the Kotlin generator.
    // The `::` reads the `main` function from the library crate of the same name.
    // `return` hands its result (`Ok` or `Err`) back to Rust, which ends the process.
    // Why:
    // The wrapper crate owns the binary name a build calls while the generator lives
    // in the UniFFI crate pinned in `rust-catalog.toml`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return main();
    // ```
    return uniffi_bindgen_kotlin_jni::main();
}

//! What:
//!     Compiles the Slint markup into Rust bindings before Cargo builds the app.
//! Why:
//!     The Windows app needs typed access to the pop-up and choice-list windows
//!     and their callbacks;
//!     Linux tests need only the pure logic,
//!     so the markup compile is skipped for non-Windows targets.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function main(): void { if (targetOs === 'windows') compileSlint('ui/pop-up.slint'); }
//! ```

/// What:
///     `fn main()` is the build script Cargo runs before compiling the crate.
/// Why:
///     Slint turns `ui/pop-up.slint` into Rust code that `include_modules!` reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void
/// ```
fn main() {
    // What: Tell Cargo to rerun this script when the markup changes.
    // Why: A changed mark-up must regenerate the included Rust code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // watch('ui/pop-up.slint');
    // ```
    println!("cargo:rerun-if-changed=ui/pop-up.slint");
    // What: Read the target operating system Cargo is compiling for.
    // Why: A Linux test build does not include the Slint window modules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const targetOs = process.env.CARGO_CFG_TARGET_OS;
    // ```
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    // What: Compile the markup only when the target is Windows.
    // Why: The Linux test binary has no window code to link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (targetOs === 'windows') compileSlint('ui/pop-up.slint');
    // ```
    if target_os == "windows" {
        // What: Compile the Slint markup and panic with a clear message on failure.
        // Why: A markup error must stop the Windows build.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // slint_build.compile('ui/pop-up.slint'); // throws on failure
        // ```
        slint_build::compile("ui/pop-up.slint").expect("compile wfwc pop-up markup");
    }
}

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
    // What: Tell Cargo to rerun this script when the empty control markup changes.
    // Why: The speed test's control window comes from that markup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // watch('ui/empty-window.slint');
    // ```
    println!("cargo:rerun-if-changed=ui/empty-window.slint");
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
        // What: Compile the speed test's empty window into the same output folder.
        // Why: The control uses the same Slint and renderer without the pop-up's markup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // compileSlint('ui/empty-window.slint');
        // ```
        let manifest_folder = std::path::PathBuf::from(
            std::env::var_os("CARGO_MANIFEST_DIR")
                .expect("Cargo sets CARGO_MANIFEST_DIR for build scripts"),
        );
        let empty_window_markup = manifest_folder.join("ui/empty-window.slint");
        let output_folder = std::path::PathBuf::from(
            std::env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR for build scripts"),
        );
        let empty_window_rust = output_folder.join("empty_window.rs");
        slint_build::compile_with_output_path(
            empty_window_markup,
            empty_window_rust,
            slint_build::CompilerConfiguration::default(),
        )
        .expect("compile wfwc pop-up empty-window markup");
    }
}

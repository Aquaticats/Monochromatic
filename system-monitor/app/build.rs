//! What:
//!     Prepares what the program embeds before Cargo builds it:
//!     the window's markup as Rust,
//!     and the third-party license notices.
//! Why:
//!     `main.rs` includes what this writes,
//!     and `--licenses` prints the notices without a file beside the program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await compileSlint('ui/app.slint');
//! writeLicenseNotices();
//! ```

/// What:
///     The text a build embeds when no notice file was given.
/// Why:
///     A development build must not need the notices task,
///     and the text says where the real notices come from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTICES_PLACEHOLDER = `This build ...`;
/// ```
const NOTICES_PLACEHOLDER: &str = "This build of Monochromatic System Monitor carries no third-party license notices.\n\
Release builds embed them: the release workflow writes them with\n\
`pants --no-pantsd export-codegen //package/system-monitor/app:notices` and builds with\n\
SYSTEM_MONITOR_THIRD_PARTY_LICENSES set to the absolute path of that file\n\
(target/THIRD-PARTY-LICENSES.txt).\n\
Every release also ships them as a separate file next to the program.\n";

/// What:
///     Writes `OUT_DIR/third_party_licenses.txt`:
///     a copy of the file named by `SYSTEM_MONITOR_THIRD_PARTY_LICENSES`,
///     or the placeholder when that variable is unset or empty.
///     With `SYSTEM_MONITOR_REQUIRE_THIRD_PARTY_LICENSES=true` a missing file stops the build.
/// Why:
///     The release binaries must carry the notices,
///     while a development build stays free of the notices task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const source = process.env.SYSTEM_MONITOR_THIRD_PARTY_LICENSES;
/// if (!source && process.env.SYSTEM_MONITOR_REQUIRE_THIRD_PARTY_LICENSES === "true") throw new Error("...");
/// writeFile(`${OUT_DIR}/third_party_licenses.txt`, source ? readFile(source) : PLACEHOLDER);
/// ```
fn write_license_notices() {
    println!("cargo:rerun-if-env-changed=SYSTEM_MONITOR_THIRD_PARTY_LICENSES");
    println!("cargo:rerun-if-env-changed=SYSTEM_MONITOR_REQUIRE_THIRD_PARTY_LICENSES");
    // What: Cargo provides the build output folder in `OUT_DIR`.
    // Why: The library includes the notice text from there by name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outDir = process.env.OUT_DIR;
    // ```
    let out_dir = std::path::PathBuf::from(
        std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR for build scripts"),
    );
    // What: `destination` is the file path `src/licenses.rs` includes.
    // Why: Both the placeholder and the real notices go through one name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const destination = join(outDir, "third_party_licenses.txt");
    // ```
    let destination = out_dir.join("third_party_licenses.txt");
    // What: `required` is true only when the release variable is exactly `true`.
    // Why: A development build leaves it unset and gets the placeholder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const required = process.env.SYSTEM_MONITOR_REQUIRE_THIRD_PARTY_LICENSES === "true";
    // ```
    let required =
        std::env::var("SYSTEM_MONITOR_REQUIRE_THIRD_PARTY_LICENSES").as_deref() == Ok("true");
    // What: `source` is the notice file path as the build variable gave it, or empty when unset.
    // Why: An unset or empty variable means a development build without notice files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = process.env.SYSTEM_MONITOR_THIRD_PARTY_LICENSES ?? "";
    // ```
    let source = std::env::var_os("SYSTEM_MONITOR_THIRD_PARTY_LICENSES").unwrap_or_default();
    if source.is_empty() {
        // What: `assert!` stops the build when the release variable demands notices and none were named.
        // Why: A release cannot silently ship the placeholder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (required) throw new Error("SYSTEM_MONITOR_REQUIRE_THIRD_PARTY_LICENSES is true ...");
        // ```
        assert!(
            !required,
            "SYSTEM_MONITOR_REQUIRE_THIRD_PARTY_LICENSES is true, but \
             SYSTEM_MONITOR_THIRD_PARTY_LICENSES names no notice file. Write it with \
             `pants --no-pantsd export-codegen //package/system-monitor/app:notices` and set \
             SYSTEM_MONITOR_THIRD_PARTY_LICENSES to the absolute path of target/THIRD-PARTY-LICENSES.txt, \
             or unset SYSTEM_MONITOR_REQUIRE_THIRD_PARTY_LICENSES for a development build without notices."
        );
        std::fs::write(&destination, NOTICES_PLACEHOLDER)
            .expect("writing the placeholder notices into OUT_DIR");
        return;
    }
    // What: `source_path` is the owned path of the notice file.
    // Why: It is read next and watched for changes by Cargo.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sourcePath = source;
    // ```
    let source_path = std::path::PathBuf::from(source);
    println!("cargo:rerun-if-changed={}", source_path.display());
    // What: `text` is the notice file read as UTF-8, or the build stops with a message naming the path.
    // Why: `include_str!` needs UTF-8 text and a missing file must not become an unexplained compile error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text: string;
    // try { text = readFile(sourcePath, "utf8"); } catch (error) { throw new Error(`... ${sourcePath}: ${error}`); }
    // ```
    let text = match std::fs::read_to_string(&source_path) {
        Ok(text) => text,
        Err(error) => panic!(
            "SYSTEM_MONITOR_THIRD_PARTY_LICENSES names {}, which cannot be read as UTF-8 text: {error}. Write it with `pants --no-pantsd export-codegen //package/system-monitor/app:notices`.",
            source_path.display()
        ),
    };
    std::fs::write(&destination, text).expect("writing the license notices into OUT_DIR");
}

/// What:
///     Cargo runs this before it compiles the package.
///     `expect` stops with this message when the markup has a mistake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const main = (): void => { ... };
/// ```
fn main() {
    slint_build::compile("ui/app.slint").expect("the window's markup has to compile");
    // What: Write the license notices `src/licenses.rs` embeds.
    // Why: See `write_license_notices`.
    write_license_notices();
}

//! Compiles the Slint UI markup into generated Rust at build time,
//!  writes the license notices the binary embeds (`src/licenses.rs`),
//!  and on Windows embeds the application icon into the .exe.

/// Shared lock-file hashing rule for the decoder-stack identity part.
/// What:
///     Includes the truepeak-core module so this app's build script hashes its own
///     Cargo.lock with the same rule Android and the tests use.
/// Why:
///     Both apps must derive the decoder part identically from their resolved decoder versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as decoderLockHash from "../truepeak-core/src/decoder_lock_hash.ts";
/// ```
#[path = "../truepeak-core/src/decoder_lock_hash.rs"]
mod decoder_lock_hash;

/// Import the display name the player's Windows version resource shows.
/// What:
///     `mod app_name;` compiles `src/app_name.rs` into this build script on Windows only,
///     whose only item is `APP_NAME`.
/// Why:
///     The version resource is written here,
///     and the program's own name must come from the one place a person's text lives.
/// Gotcha:
///   `#[cfg(windows)]` tests the host that runs the build script,
/// as the icon embedding does;
/// on Linux the module would be dead code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // only on win32:
/// import { APP_NAME } from "./src/app_name";
/// ```
#[cfg(windows)]
#[path = "src/app_name.rs"]
mod app_name;

/// Import the numeric Windows file version rule shared with the desktop library's tests.
#[cfg(windows)]
#[path = "src/windows_version_resource.rs"]
mod windows_version_resource;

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
    println!("cargo:rerun-if-changed=../truepeak-core/src/decoder_lock_hash.rs");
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

/// What:
///     The text a build embeds when no notice file was given.
/// Why:
///      Development builds must not need cargo-about;
/// the text says how to get the real notices.
const NOTICES_PLACEHOLDER: &str =
    "This build of Music Player carries no third-party license notices.
Release builds embed them: the release workflow writes them with
`pants --no-pantsd export-codegen //package/music-player/desktop-app:notices` and builds with
MUSIC_PLAYER_THIRD_PARTY_LICENSES set to that file (target/THIRD-PARTY-LICENSES.txt).
Every release also ships them as a separate file next to the programs.
";

/// What:
///     Writes `OUT_DIR/third_party_licenses.txt`:
/// a copy of the file named by `MUSIC_PLAYER_THIRD_PARTY_LICENSES`,
/// or the placeholder when the variable is unset or empty.
///           With `MUSIC_PLAYER_REQUIRE_THIRD_PARTY_LICENSES=true` a missing variable stops the build.
/// Why:
///      The release binaries must carry the notices (the single Windows executable has nothing beside it),
///           while a development build stays free of the cargo-about step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const source = process.env.MUSIC_PLAYER_THIRD_PARTY_LICENSES;
/// if (!source && process.env.MUSIC_PLAYER_REQUIRE_THIRD_PARTY_LICENSES === "true") throw new Error("...");
/// writeFile(`${OUT_DIR}/third_party_licenses.txt`, source ? readFile(source) : PLACEHOLDER);
/// ```
fn write_license_notices() {
    println!("cargo:rerun-if-env-changed=MUSIC_PLAYER_THIRD_PARTY_LICENSES");
    println!("cargo:rerun-if-env-changed=MUSIC_PLAYER_REQUIRE_THIRD_PARTY_LICENSES");
    let out_dir = std::path::PathBuf::from(
        std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR for build scripts"),
    );
    let destination = out_dir.join("third_party_licenses.txt");
    let required =
        std::env::var("MUSIC_PLAYER_REQUIRE_THIRD_PARTY_LICENSES").as_deref() == Ok("true");
    let source = std::env::var_os("MUSIC_PLAYER_THIRD_PARTY_LICENSES").unwrap_or_default();
    if source.is_empty() {
        assert!(
            !required,
            "MUSIC_PLAYER_REQUIRE_THIRD_PARTY_LICENSES is true, but MUSIC_PLAYER_THIRD_PARTY_LICENSES names no notice \
             file. Write it with `pants --no-pantsd export-codegen //package/music-player/desktop-app:notices` and set \
             MUSIC_PLAYER_THIRD_PARTY_LICENSES to the absolute path of target/THIRD-PARTY-LICENSES.txt, or unset \
             MUSIC_PLAYER_REQUIRE_THIRD_PARTY_LICENSES for a development build without notices."
        );
        std::fs::write(&destination, NOTICES_PLACEHOLDER)
            .expect("writing the placeholder notices into OUT_DIR");
        return;
    }
    let source_path = std::path::PathBuf::from(source);
    println!("cargo:rerun-if-changed={}", source_path.display());
    let text = match std::fs::read_to_string(&source_path) {
        Ok(text) => text,
        Err(error) => panic!(
            "MUSIC_PLAYER_THIRD_PARTY_LICENSES names {}, which cannot be read as UTF-8 text: {error}. Write it with \
             `pants --no-pantsd export-codegen //package/music-player/desktop-app:notices`.",
            source_path.display()
        ),
    };
    // A notice file always lists Rust crates; anything else is the wrong file.
    assert!(
        text.contains("Rust crates under"),
        "{} lists no Rust crate, so it is not a notice file written by the notices task.",
        source_path.display()
    );
    std::fs::write(&destination, text).expect("writing the license notices into OUT_DIR");
}

fn main() {
    // Produce the decoder part of the cache identity from Cargo.lock.
    write_decoder_stack_id();
    // Compile through `slint-project.json`, the one place the Slint edition and the entry file are named.
    slint_build::compile("slint-project.json").expect("Slint UI compilation failed");

    // What:     Write the license notices `src/licenses.rs` embeds.
    // Why:      See `write_license_notices`.
    write_license_notices();

    // What:     `#[cfg(windows)]` is a conditional-compilation attribute. It
    //           tells the Rust compiler to keep the statement directly below it
    //           ONLY when this build script is compiled for a Windows host; on
    //           Linux and macOS the statement is physically removed before
    //           compilation, so nothing runs there. This tests the HOST that
    //           runs the build script, not the target. The shipped Windows
    //           binaries are built natively (host == target), so the icon is
    //           embedded. A cross-compile of the GNU target from Linux (the
    //           `build:windows-gnu` task in a container) is a proof of the
    //           toolchain only: there the host is Linux, this statement is
    //           removed, and the resulting .exe carries no icon.
    // Why:      Embedding an icon resource into an executable is a Windows-only
    //           concept. The macOS icon lives in the .app bundle and Linux uses
    //           the .desktop file's `Icon=` name, so neither needs this.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.platform === "win32") embedWindowsIcon();
    // ```
    #[cfg(windows)]
    embed_windows_icon();
}

// What:     A plain function declaration named `embed_windows_icon`, taking no
//           arguments and returning nothing (Rust's `()`, i.e. void). The
//           `#[cfg(windows)]` attribute means the whole function only exists in a
//           Windows build, mirroring its call site; non-Windows builds never see
//           it and never pull in the winresource crate (itself gated to
//           cfg(windows) in Cargo.toml).
// Why:      Keeps the Windows-only logic out of `main` and out of every other
//           platform's compile entirely.
//
// In TS you'd write (pseudocode):
// ```ts
// function embedWindowsIcon(): void { ... }
// ```
#[cfg(windows)]
fn embed_windows_icon() {
    println!("cargo:rerun-if-changed=asset/music-player.ico");
    // What:     `winresource::WindowsResource::new()` calls the associated
    //           function `new` on the `WindowsResource` type from the
    //           `winresource` crate, producing a fresh builder value.
    //           `let mut resource` binds it to a MUTABLE local (`mut` is needed
    //           because the next line changes it; a bare `let` would be
    //           read-only).
    // Why:      The builder accumulates what to embed (here, the icon) and then
    //           compiles it into a `.res` object file the linker bakes into the
    //           .exe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resource = new WindowsResource();
    // ```
    let mut resource = winresource::WindowsResource::new();

    // What:     `.set_icon(...)` is a method on the builder recording the path to
    //           the .ico to embed. The argument is the committed icon produced by
    //           the `gen:icons` task.
    // Why:      Tells winresource which icon the .exe should carry, shown by
    //           Explorer, the taskbar, and Alt-Tab on Windows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resource.setIcon("asset/music-player.ico");
    // ```
    resource.set_icon("asset/music-player.ico");

    // What:     `.set("ProductName", app_name::APP_NAME)` records the product name Windows shows in
    //           the executable's Properties dialog and the media panel.
    //           `app_name::APP_NAME` is the shared `Music Player` constant.
    // Why:      `winresource::new()` defaults `ProductName` to the Cargo package name `music-player`,
    //           which is the lower-case tool name rather than the name a person reads.
    // Gotcha:   The Cargo package name itself stays `music-player`, which `--version` still prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resource.set("ProductName", APP_NAME);
    // ```
    resource.set("ProductName", app_name::APP_NAME);

    // What:     `.set("FileDescription", app_name::APP_NAME)` sets the description Windows shows for
    //           the executable in Explorer and task dialogs; `winresource::new()` also defaults it to
    //           the Cargo package name.
    // Why:      Windows shows `FileDescription` as the application name in tools and dialogs, so it
    //           must say `Music Player` too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resource.set("FileDescription", APP_NAME);
    // ```
    resource.set("FileDescription", app_name::APP_NAME);

    // What:     Set the binary FILEVERSION and PRODUCTVERSION words from Cargo's package version parts, with suffix 99
    //           for a plain version and N for -alpha.N, so the numeric resource carries the alpha too.
    // Why:      winresource's default words ignore the prerelease, which would give an alpha and its plain version the
    //           same binary version. The string file version still carries the whole package version.
    let version_words = windows_version_resource::windows_version_words(
        &std::env::var("CARGO_PKG_VERSION_MAJOR")
            .expect("cargo sets CARGO_PKG_VERSION_MAJOR for build scripts"),
        &std::env::var("CARGO_PKG_VERSION_MINOR")
            .expect("cargo sets CARGO_PKG_VERSION_MINOR for build scripts"),
        &std::env::var("CARGO_PKG_VERSION_PATCH")
            .expect("cargo sets CARGO_PKG_VERSION_PATCH for build scripts"),
        &std::env::var("CARGO_PKG_VERSION_PRE").unwrap_or_default(),
    )
    .expect("the package version can be written as a Windows file version");
    let version_value = windows_version_resource::packed_version(version_words);
    resource.set_version_info(winresource::VersionInfo::FILEVERSION, version_value);
    resource.set_version_info(winresource::VersionInfo::PRODUCTVERSION, version_value);

    // What:     `.compile()` runs the Windows resource compiler (rc.exe from the
    //           Windows SDK for the MSVC targets, `windres` from MinGW-w64 binutils
    //           for the GNU target; winresource picks by the target environment) to turn the recorded resources into
    //           a `.res` file and tells Cargo to link it into the binary. It
    //           returns a `Result` (Rust's ok-or-error value); `.expect("...")`
    //           unwraps the success case and PANICS with the given message if it
    //           is an error, failing the build loudly.
    // Why:      A missing or broken resource compiler should stop the build with a
    //           clear message rather than silently shipping an icon-less .exe.
    // Gotcha:   `.expect` on an error aborts the whole build script; there is no
    //           silent fallback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resource.compile(); // throws on failure
    // ```
    resource
        .compile()
        .expect("embedding the Windows icon into the .exe failed");
}

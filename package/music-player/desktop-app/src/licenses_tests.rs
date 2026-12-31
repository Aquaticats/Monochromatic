// What:     Unit tests for `licenses.rs`: the embedded text and the printer's three outcomes (written, closed pipe,
//           other error).
// Why:      `--licenses` is the only way a user of the single Windows executable reaches the notices, so its output
//           and its exit behavior are part of the release promise.

use super::*;

// What:     A sink that fails every write with one fixed error kind.
// Why:      Drives the printer's error branches without a real pipe or file.
struct FailingSink {
    kind: ErrorKind,
}

impl Write for FailingSink {
    fn write(
        &mut self,
        _buffer: &[u8],
    ) -> std::io::Result<usize> {
        return Err(std::io::Error::from(self.kind));
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

// What:     The embedded text is either the release notices or the text a build without them carries.
// Why:      Both are legitimate builds; anything else means build.rs embedded the wrong file.
#[test]
fn embedded_text_is_the_notices_or_the_note_about_them() {
    let release = NOTICES.contains("license notices") && NOTICES.contains("Rust crates under");
    let development = NOTICES.contains("MUSIC_PLAYER_THIRD_PARTY_LICENSES");
    assert!(
        release || development,
        "unexpected embedded text: {}",
        &NOTICES[..NOTICES.len().min(400)]
    );
}

// What:     When the build embedded the release notices, they name the crates the release depends on.
// Why:      A positive control on content: Slint, opus1 and twox-hash are compiled into every desktop binary.
#[test]
fn release_notices_name_known_crates() {
    if !NOTICES.contains("Rust crates under") {
        return;
    }
    for name in ["\nslint ", "\nopus1 ", "\ntwox-hash ", "\naes-gcm "] {
        assert!(NOTICES.contains(name), "the notices do not name{name}");
    }
}

// What:     When the build embedded the release notices, they name the fork the Slint crates come from.
// Why:      The desktop player takes Slint from the fork (D218), whose source is not crates.io.
#[test]
fn release_notices_name_the_slint_fork_source() {
    if !NOTICES.contains("Rust crates under") {
        return;
    }
    assert!(
        NOTICES.contains("https://github.com/Aquaticat/slint"),
        "the notices do not name the Slint fork"
    );
}

// What:     When the build embedded the release notices, they name the source of the adapted metadata tables.
// Why:      MPL-2.0 asks the source of changed files to be available; the notice names the fork's address (D195).
#[test]
fn release_notices_name_the_metadata_source_and_decoder_authors() {
    if !NOTICES.contains("Rust crates under") {
        return;
    }
    assert!(
        NOTICES.contains("https://github.com/Aquaticat/Symphonia"),
        "the notices do not name the Symphonia fork"
    );
    for text in [
        "package/audio-file-facts/core-rust/src",
        "src/standard_tag_table.rs",
        "Mozilla Public License",
        "Opus decoder and original authors",
        "Mata Network AAC, MP3 and Vorbis decoders",
        "MP3 math functions",
        "Vorbis setup data",
        "oxideav-opus ",
    ] {
        assert!(NOTICES.contains(text), "missing decoder notice {text}");
    }
}

// What:     The printer writes exactly the embedded text.
// Why:      `--licenses` must print the notices byte for byte, nothing added or cut.
#[test]
fn write_notices_writes_the_whole_text() {
    let mut buffer: Vec<u8> = Vec::new();
    write_notices(&mut buffer).expect("writing to a buffer succeeds");
    assert_eq!(buffer, NOTICES.as_bytes());
}

// What:     A closed pipe ends the listing without an error.
// Why:      `music-player --licenses | head` must exit 0, not report a failure.
#[test]
fn write_notices_treats_a_closed_pipe_as_done() {
    let mut sink = FailingSink {
        kind: ErrorKind::BrokenPipe,
    };
    assert!(write_notices(&mut sink).is_ok());
}

// What:     Any other write failure is returned.
// Why:      A full disk or a revoked handle must not look like a successful listing.
#[test]
fn write_notices_returns_other_errors() {
    let mut sink = FailingSink {
        kind: ErrorKind::PermissionDenied,
    };
    let error = write_notices(&mut sink).expect_err("a denied write is an error");
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
}

// What:     When the build embedded the release notices, they carry the Slint license text and name every Slint crate.
// Why:      The desktop programs use Slint under its Royalty-free license, which is met by the AboutSlint widget in the
//           Licenses page and by shipping the license text with the program; GPL-3.0-only is no longer the license in use.
#[test]
fn release_notices_carry_the_slint_royalty_free_license() {
    if !NOTICES.contains("Rust crates under") {
        return;
    }
    assert!(
        NOTICES.contains("Slint Royalty-free Desktop, Mobile, and Web Applications License"),
        "the Slint license title"
    );
    assert!(
        NOTICES.contains("Display the [`AboutSlint`]"),
        "the attribution condition of section 2"
    );
    for name in [
        "\nslint 1.",
        "\nslint-macros 1.",
        "\ni-slint-core 1.",
        "\ni-slint-backend-winit 1.",
    ] {
        assert!(
            NOTICES.contains(name),
            "the Slint section does not name{name}"
        );
    }
    assert!(
        !NOTICES.contains("(GPL-3.0-only)"),
        "the notices no longer say the program is used under GPL-3.0-only"
    );
}

/// What:
/// `third-party-notices.ts` resolves its package and repository paths through `fileURLToPath` when the checkout
/// path contains a space.
/// Why:
/// `URL.pathname` is percent-encoded,
/// so a checkout under a path with a space failed to find the vendored license
/// and stopped the notices task before writing the file.
#[cfg(unix)]
#[test]
fn the_notices_script_finds_its_files_under_a_path_with_a_space() {
    use std::os::unix::fs::PermissionsExt;
    use std::path::{
        Path,
        PathBuf,
    };
    use std::process::Command;

    /// Writes `contents` to `path`,
    /// making the file executable when asked.
    fn write_file(
        path: &Path,
        contents: &str,
        executable: bool,
    ) {
        std::fs::create_dir_all(path.parent().expect("a named parent"))
            .expect("the fixture parent is created");
        std::fs::write(path, contents).expect("the fixture file is written");
        if executable {
            let mut permissions = std::fs::metadata(path)
                .expect("the fixture exists")
                .permissions();
            permissions.set_mode(0o755);
            std::fs::set_permissions(path, permissions).expect("the fixture is executable");
        }
    }

    /// Copies a file of the checkout into the fixture tree.
    fn copy(
        from: &Path,
        to: &Path,
    ) {
        std::fs::create_dir_all(to.parent().expect("a named parent"))
            .expect("the fixture parent is created");
        std::fs::copy(from, to).expect("the fixture file is copied");
    }

    let nanos: u128 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| return elapsed.as_nanos());
    let root: PathBuf = crate::test_scratch::scratch_root().join(format!(
        "third-party-notices-path with space-{}-{nanos}",
        std::process::id()
    ));
    let package: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // Test containers mount the player without the repository root.
    // Use the same license texts shipped in the crate to populate the fixture.
    let licenses = package.join("LICENSES");
    let fixture_repository = root.join("repo");
    let fixture_desktop = fixture_repository.join("package/music-player/desktop-app");
    let decoder_directory = "package/audio-decode/core-rust/LICENSES";
    let grants = [
        "oggdec-MIT.txt",
        "opus1-BSD-3-Clause.txt",
        "mata-network-Apache-2.0.txt",
        "rusty-mp3-libm.txt",
        "rusty-vorbis-NOTICE.txt",
    ];
    let decoder_licenses = package.join("../../audio-decode/core-rust/LICENSES");
    for grant in grants {
        copy(
            &decoder_licenses.join(grant),
            &fixture_repository.join(decoder_directory).join(grant),
        );
    }
    for (from, to) in [
        (
            package.join("../../audio-file-facts/core-rust/NOTICE.md"),
            fixture_repository.join("package/audio-file-facts/core-rust/NOTICE.md"),
        ),
        (
            package.join("../../audio-file-facts/core-rust/LICENSES/MPL-2.0.txt"),
            fixture_repository.join("package/audio-file-facts/core-rust/LICENSES/MPL-2.0.txt"),
        ),
        (
            package.join("../../audio-decode/core-rust/NOTICE.md"),
            fixture_repository.join("package/audio-decode/core-rust/NOTICE.md"),
        ),
        (
            package.join("bin/third-party-notices.ts"),
            fixture_desktop.join("bin/third-party-notices.ts"),
        ),
        (
            package.join("../../third-party-notices/core/src/about-config.ts"),
            fixture_repository.join("package/third-party-notices/core/src/about-config.ts"),
        ),
        (
            package.join("../../third-party-notices/core/src/android-section.ts"),
            fixture_repository.join("package/third-party-notices/core/src/android-section.ts"),
        ),
        (
            package.join("../../third-party-notices/core/src/application-notices.ts"),
            fixture_repository.join("package/third-party-notices/core/src/application-notices.ts"),
        ),
        (
            package.join("../../third-party-notices/core/src/cargo-runner.ts"),
            fixture_repository.join("package/third-party-notices/core/src/cargo-runner.ts"),
        ),
        (
            package.join("../../third-party-notices/core/src/commands.ts"),
            fixture_repository.join("package/third-party-notices/core/src/commands.ts"),
        ),
        (
            package.join("../../third-party-notices/core/src/format.ts"),
            fixture_repository.join("package/third-party-notices/core/src/format.ts"),
        ),
        (
            package.join("../../third-party-notices/core/src/generate.ts"),
            fixture_repository.join("package/third-party-notices/core/src/generate.ts"),
        ),
        (
            package.join("../../third-party-notices/core/src/index.ts"),
            fixture_repository.join("package/third-party-notices/core/src/index.ts"),
        ),
        (
            package.join("../../third-party-notices/core/src/notice-sections.ts"),
            fixture_repository.join("package/third-party-notices/core/src/notice-sections.ts"),
        ),
        (
            package.join("../../third-party-notices/core/src/slint-license.ts"),
            fixture_repository.join("package/third-party-notices/core/src/slint-license.ts"),
        ),
        (
            package.join("../../third-party-notices/core/src/types.ts"),
            fixture_repository.join("package/third-party-notices/core/src/types.ts"),
        ),
        (
            package.join("Cargo.toml"),
            fixture_desktop.join("Cargo.toml"),
        ),
        (
            package.join("LICENSES/OFL-1.1.txt"),
            fixture_desktop.join("LICENSES/OFL-1.1.txt"),
        ),
        (
            package.join("notices/slint-royalty-free-2.0.md"),
            fixture_desktop.join("notices/slint-royalty-free-2.0.md"),
        ),
        (
            package.join("notices/mingw-w64-runtime.txt"),
            fixture_desktop.join("notices/mingw-w64-runtime.txt"),
        ),
        (
            package.join("notices/winpthreads.txt"),
            fixture_desktop.join("notices/winpthreads.txt"),
        ),
        (
            licenses.join("LGPL-3.0-or-later.txt"),
            fixture_repository.join("LICENSE"),
        ),
        (
            licenses.join("GPL-3.0-or-later.txt"),
            fixture_repository.join("LICENSES/GPL-3.0-or-later.txt"),
        ),
        (
            licenses.join("Apache-2.0.txt"),
            fixture_repository.join("LICENSES/Apache-2.0.txt"),
        ),
    ] {
        copy(&from, &to);
    }
    write_file(
        &fixture_repository.join("package.json"),
        "{\"type\": \"module\"}\n",
        false,
    );
    let script = fixture_desktop.join("bin/third-party-notices.ts");
    assert!(
        script.is_file(),
        "the script copy exists in the path with a space"
    );
    let crate_directory = root.join("crate");
    write_file(
        &crate_directory.join("about.toml"),
        "targets = [\"x86_64-unknown-linux-gnu\"]\naccepted = [\"MIT\"]\n",
        false,
    );
    let slint_manifest = root.join("slint/Cargo.toml");
    write_file(&slint_manifest, "[package]\nname = \"slint\"\n", false);
    copy(
        &package.join("notices/slint-royalty-free-2.0.md"),
        &root.join("slint/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md"),
    );
    let sysroot = root.join("sysroot");
    write_file(
        &sysroot.join("share/doc/rust/COPYRIGHT-library.html"),
        "<p>Rust standard library notice.</p>\n",
        false,
    );
    let bin = root.join("bin");
    write_file(
        &bin.join("cargo-about"),
        "#!/usr/bin/env node\nconst fs = process.getBuiltinModule('node:fs');\nconst args = process.argv.slice(2);\nif (args.includes('--version')) { console.log('cargo-about 0.9.2'); process.exit(0); }\nconst out = args[args.indexOf('--output-file') + 1];\nfs.writeFileSync(out, JSON.stringify({\n  licenses: [{ id: 'MIT', name: 'MIT License', text: 'MIT license text', used_by: [{ crate: { name: 'fake-crate', version: '1.0.0' } }] }],\n  crates: [{ package: { name: 'slint', version: '1.20.0', manifest_path: process.env.FAKE_SLINT_MANIFEST }, license: 'GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-4.0' }],\n}));\n",
        true,
    );
    write_file(
        &bin.join("cargo"),
        "#!/usr/bin/env node\nconst args = process.argv.slice(2);\nif (args[0] === 'tree') { console.log('fake-crate v1.0.0'); }\n",
        true,
    );
    write_file(
        &bin.join("rustc"),
        "#!/usr/bin/env node\nconst args = process.argv.slice(2);\nif (args[0] === '--print' && args[1] === 'sysroot') { console.log(process.env.FAKE_SYSROOT); } else { console.log('rustc 1.90.0 (fixture)'); }\n",
        true,
    );
    let path = std::env::join_paths(std::iter::once(bin.clone()).chain(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    )))
    .expect("the fixture PATH joins");
    let output = root.join("out/THIRD-PARTY-LICENSES.txt");
    let status = Command::new("node")
        .arg(&script)
        .args([
            "--product",
            "desktop",
            "--crate",
            crate_directory.to_str().expect("the crate path is UTF-8"),
            "--output",
            output.to_str().expect("the output path is UTF-8"),
            "--skip-fetch",
        ])
        .env("PATH", path)
        .env("FAKE_SLINT_MANIFEST", &slint_manifest)
        .env("FAKE_SYSROOT", &sysroot)
        .output()
        .expect("node runs the script");
    let notice_result = std::fs::read_to_string(&output);
    let stderr = String::from_utf8_lossy(&status.stderr);
    std::fs::remove_dir_all(&root).ok();
    assert!(
        status.status.success(),
        "the script runs from a path with a space: {stderr}"
    );
    assert!(
        !stderr.contains("ENOENT"),
        "no fixture path is percent-encoded: {stderr}"
    );
    let generated = notice_result.expect("the notices are written");
    assert!(generated.contains("src/standard_tag_table.rs"));
    assert!(
        generated.contains("https://github.com/Aquaticat/slint"),
        "the desktop notice intro names the Slint fork"
    );
    let mpl = std::fs::read_to_string(
        package.join("../../audio-file-facts/core-rust/LICENSES/MPL-2.0.txt"),
    )
    .expect("MPL text");
    assert!(generated.contains(mpl.trim()));
    assert!(generated.contains("libavformat/flacdec.c"));
    assert!(generated.contains("libavformat/oggdec.c"));
    for grant in grants {
        let text = std::fs::read_to_string(decoder_licenses.join(grant)).expect("source license");
        assert!(
            generated.contains(text.trim()),
            "the entire {grant} is included"
        );
    }
}

//! Unit tests of the `deb` route and its `ar` and `data.tar` reader:
//! one good package,
//! each hostile member of a package,
//! a changed sum,
//! and the observation a published copy answers with.

/// Imports `fs` from `std` for writing fixture packages and reading installed files.
use std::fs;
/// Imports `Write` from `std::io` for the gzip encoder.
use std::io::Write;
/// Imports `Command` from `std::process` to make an xz or zstd data.tar through the same system programs the reader uses.
use std::process::Command;
/// Imports `Path` and `PathBuf` from `std::path`.
use std::path::PathBuf;

/// Imports `Compression` and `GzEncoder` from `flate2`,
/// the same gzip encoder the crate already depends on.
use flate2::Compression;
/// Imports `GzEncoder` from `flate2::write`.
use flate2::write::GzEncoder;

/// Imports `COMPLETE_MARKER` from `super::archive_staging`.
use super::archive_staging::COMPLETE_MARKER;
/// Imports `unpack_deb` from `super::deb_archive`.
use super::deb_archive::unpack_deb;
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports `Rig` from `super::fakes`.
use super::fakes::Rig;
/// Imports the digest of a fixture package.
use super::hash::sha256_hex;
/// Imports the route installer.
use super::install_deb::install_deb;
/// Imports `is_executable` and `tool_install_dir` from `super::layout`.
use super::layout::{
    is_executable,
    tool_install_dir,
};
/// Imports the model types a deb lock row is built from.
use super::model::{
    Artifact,
    Declaration,
    LockedTool,
    Options,
    OsFamily,
    Request,
    Route,
};
/// Imports `observe_tool` from `super::observe`.
use super::observe::observe_tool;

/// The tool id the deb tests use.
const DEB_ID: &str = "session-manager-plugin";
/// The version the lock row pins in the route tests.
const DEB_VERSION: &str = "1.2.936.0";
/// The program path inside the Amazon Session Manager plugin package.
const DEB_PROGRAM: &str = "usr/local/sessionmanagerplugin/bin/session-manager-plugin";
/// The program's file name in the version directory.
const DEB_BIN: &str = "session-manager-plugin";
/// The URL the fake network serves the fixture package from.
const DEB_URL: &str = "https://s3.amazonaws.com/session-manager-downloads/plugin/1.2.936.0/ubuntu_64bit/session-manager-plugin.deb";

/// One tar member a fixture tar holds.
struct Member<'a> {
    /// Member path as written in the tar header.
    name: &'a str,
    /// Unix permission bits.
    mode: u32,
    /// Tar type flag (`0` regular,
    /// `5` directory,
    /// `2` symbolic link,
    /// `3` character device).
    flag: u8,
    /// Member bytes.
    data: Vec<u8>,
    /// Link target for a link member.
    link: &'a str,
}

/// What:
/// Builds one 512-byte tar header for `member`.
/// Why:
/// The hostile fixtures need headers whose flag,
/// mode or declared size differ from a well-formed regular file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tarHeader(member: Member): Uint8Array
/// ```
fn tar_header(member: &Member<'_>) -> [u8; 512] {
    let mut header: [u8; 512] = [0; 512];
    let name_bytes: &[u8] = member.name.as_bytes();
    let name_copy: usize = if name_bytes.len() < 100 {
        name_bytes.len()
    } else {
        100
    };
    header[..name_copy].copy_from_slice(&name_bytes[..name_copy]);
    let mode_text: String = format!("{:07o}\0", member.mode);
    header[100..108].copy_from_slice(mode_text.as_bytes());
    let size_text: String = format!("{:011o}\0", member.data.len());
    header[124..136].copy_from_slice(size_text.as_bytes());
    header[148..156].copy_from_slice(b"        ");
    header[156] = member.flag;
    let link_bytes: &[u8] = member.link.as_bytes();
    let link_copy: usize = if link_bytes.len() < 100 {
        link_bytes.len()
    } else {
        100
    };
    header[157..157 + link_copy].copy_from_slice(&link_bytes[..link_copy]);
    header[257..263].copy_from_slice(b"ustar\0");
    header[263..265].copy_from_slice(b"00");
    let mut sum: u64 = 0;
    for byte in header {
        sum += byte as u64;
    }
    let checksum_text: String = format!("{sum:06o}\0 ");
    header[148..156].copy_from_slice(checksum_text.as_bytes());
    return header;
}

/// What:
/// Builds an uncompressed tar holding `members` followed by the two zero blocks that end a tar.
/// Why:
/// Every fixture package wraps one of these in gzip and an `ar` archive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tarOf(members: Member[]): Uint8Array
/// ```
fn tar_of(members: &[Member<'_>]) -> Vec<u8> {
    let mut tar: Vec<u8> = Vec::new();
    for member in members {
        tar.extend_from_slice(&tar_header(member));
        tar.extend_from_slice(&member.data);
        let remainder: usize = member.data.len() % 512;
        if remainder != 0 {
            tar.extend(std::iter::repeat_n(0u8, 512 - remainder));
        }
    }
    tar.extend_from_slice(&[0u8; 512]);
    tar.extend_from_slice(&[0u8; 512]);
    return tar;
}

/// A directory member.
fn a_directory<'a>(name: &'a str) -> Member<'a> {
    return Member {
        name,
        mode: 0o755,
        flag: b'5',
        data: Vec::new(),
        link: "",
    };
}

/// A regular file member.
fn a_file<'a>(
    name: &'a str,
    mode: u32,
    data: &[u8],
) -> Member<'a> {
    return Member {
        name,
        mode,
        flag: b'0',
        data: data.to_vec(),
        link: "",
    };
}

/// What:
/// Compresses `bytes` with gzip.
/// Why:
/// The Amazon package and the package fixtures carry `data.tar.gz`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gzipOf(bytes: Uint8Array): Uint8Array
/// ```
fn gzip_of(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(bytes).expect("write the fixture tar");
    return encoder.finish().expect("finish the fixture gzip");
}

/// What:
/// Builds an `ar` archive holding `members`.
/// Why:
/// The outer layer of a `.deb` is an `ar` archive,
/// and the hostile fixtures need it to hold two `data.tar` members or a truncated one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ar_archive(members: [string, Uint8Array][]): Uint8Array
/// ```
fn ar_archive(members: &[(&str, &[u8])]) -> Vec<u8> {
    let mut archive: Vec<u8> = b"!<arch>\n".to_vec();
    for (name, data) in members {
        let mut header: [u8; 60] = [b' '; 60];
        let name_bytes: &[u8] = name.as_bytes();
        let copied: usize = if name_bytes.len() < 16 {
            name_bytes.len()
        } else {
            16
        };
        header[..copied].copy_from_slice(&name_bytes[..copied]);
        if copied < 16 {
            header[copied] = b'/';
        }
        let size_text: String = data.len().to_string();
        header[48..48 + size_text.len()].copy_from_slice(size_text.as_bytes());
        header[58] = b'`';
        header[59] = b'\n';
        archive.extend_from_slice(&header);
        archive.extend_from_slice(data);
        if data.len() % 2 == 1 {
            archive.push(b'\n');
        }
    }
    return archive;
}

/// What:
/// A package whose data archive holds the named program and other files a package normally carries.
/// Why:
/// The good fixture proves only the named program is written and the other members are not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function a_package(program: string, content: Uint8Array): Uint8Array
/// ```
fn a_package(
    program: &str,
    content: &[u8],
) -> Vec<u8> {
    let tar: Vec<u8> = tar_of(&[
        a_directory("usr/"),
        a_directory("usr/local/"),
        a_directory("usr/local/sessionmanagerplugin/"),
        a_directory("usr/local/sessionmanagerplugin/bin/"),
        a_file(program, 0o755, content),
        a_file(
            "usr/share/doc/sessionmanagerplugin/README.md",
            0o644,
            b"docs\n",
        ),
    ]);
    let data: Vec<u8> = gzip_of(&tar);
    return ar_archive(&[
        ("debian-binary", b"2.0\n"),
        ("control.tar.gz", b"control"),
        ("data.tar.gz", &data),
    ]);
}


/// What:
/// A package whose data archive is compressed by the system `xz` or `zstd` program.
/// Why:
/// The xz and zstd streams are decompressed by those programs,
/// so their fixtures are made by the same programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function a_program_compressed_package(suffix: string, compressor: string, content: Uint8Array): Uint8Array
/// ```
fn a_program_compressed_package(
    suffix: &str,
    compressor: &str,
    content: &[u8],
) -> Vec<u8> {
    let tar: Vec<u8> = tar_of(&[a_file(DEB_PROGRAM, 0o755, content)]);
    let directory = crate::test_scratch::scratch();
    let input: PathBuf = directory.path().join("data.tar");
    fs::write(&input, &tar).expect("write the fixture tar");
    let output = Command::new(compressor)
        .arg("--compress")
        .arg("--stdout")
        .arg(&input)
        .output()
        .expect("run the fixture compressor");
    assert!(
        output.status.success(),
        "{compressor} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let name: String = format!("data.tar.{suffix}");
    return ar_archive(&[(name.as_str(), output.stdout.as_slice())]);
}

/// What:
/// A deb lock row for the Session Manager plugin with the given URL and sum.
/// Why:
/// The route tests need a row that names the package member and pins the digest the download is checked against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function a_deb_tool(url: string, sha256: string): LockedTool
/// ```
fn a_deb_tool(
    url: &str,
    sha256: &str,
) -> LockedTool {
    let options: Options = Options {
        deb_program: Some(DEB_PROGRAM.to_string()),
        ..Options::default()
    };
    let declaration: Declaration = Declaration {
        id: DEB_ID.to_string(),
        request: Request::parse(&format!("session-manager-plugin@{DEB_VERSION}"))
            .expect("the fixture request parses"),
        route: Route::Deb,
        manager: None,
        package_id: None,
        bins: vec![DEB_BIN.to_string()],
        os: Some(vec![OsFamily::Linux]),
        env: Vec::new(),
        options,
    };
    return LockedTool {
        declaration,
        version: DEB_VERSION.to_string(),
        artifacts: vec![(
            "linux-x64".to_string(),
            Artifact {
                url: url.to_string(),
                sha256: sha256.to_string(),
            },
        )],
    };
}

/// What:
/// Writes `package` into a fresh scratch directory and calls `unpack_deb` on it.
/// Why:
/// The hostile fixtures are judged by the archive reader alone,
/// without a download or a network fake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unpack_fixture(package: Uint8Array): Result<void, ToolchainError>
/// ```
fn unpack_fixture(package: &[u8]) -> (tempfile::TempDir, Result<(), ToolchainError>) {
    let directory = crate::test_scratch::scratch();
    let deb: PathBuf = directory.path().join("fixture.deb");
    fs::write(&deb, package).expect("write the fixture package");
    let into: PathBuf = directory.path().join("into");
    fs::create_dir_all(&into).expect("make the unpack directory");
    let result = unpack_deb(&deb, &into, DEB_PROGRAM, DEB_BIN);
    return (directory, result);
}

/// The text of a refusal.
fn refusal_text(error: &ToolchainError) -> String {
    return error.lines.join("\n");
}

#[test]
fn the_named_program_is_the_only_file_unpacked() {
    let content: &[u8] = b"#!/bin/sh\necho 1.2.936.0\n";
    let package: Vec<u8> = a_package(DEB_PROGRAM, content);
    let directory = crate::test_scratch::scratch();
    let deb: PathBuf = directory.path().join("fixture.deb");
    fs::write(&deb, &package).expect("write the fixture package");
    let into: PathBuf = directory.path().join("into");
    fs::create_dir_all(&into).expect("make the unpack directory");
    unpack_deb(&deb, &into, DEB_PROGRAM, DEB_BIN).expect("the good package unpacks");
    let listed: Vec<String> = fs::read_dir(&into)
        .expect("list the unpack directory")
        .flatten()
        .map(|entry| {
            return entry
                .file_name()
                .to_str()
                .expect("a UTF-8 name")
                .to_string();
        })
        .collect();
    assert_eq!(listed, vec![DEB_BIN.to_string()]);
    let program: PathBuf = into.join(DEB_BIN);
    assert_eq!(fs::read(&program).expect("read the program"), content);
    assert!(is_executable(&program), "the program is executable");
}

#[test]
fn a_member_path_with_dotdot_is_refused() {
    let tar: Vec<u8> = tar_of(&[
        a_file(DEB_PROGRAM, 0o755, b"program"),
        a_file("usr/../../escape", 0o644, b"escape"),
    ]);
    let package: Vec<u8> = ar_archive(&[("data.tar.gz", &gzip_of(&tar))]);
    let (directory, result) = unpack_fixture(&package);
    let error: ToolchainError = result.expect_err("the hostile package is refused");
    assert!(
        refusal_text(&error).contains("leaves the version directory"),
        "{}",
        refusal_text(&error)
    );
    assert!(!directory.path().join("into").join(DEB_BIN).exists());
}

#[test]
fn an_absolute_member_path_is_refused() {
    let tar: Vec<u8> = tar_of(&[
        a_file(DEB_PROGRAM, 0o755, b"program"),
        a_file("/etc/escape", 0o644, b"escape"),
    ]);
    let package: Vec<u8> = ar_archive(&[("data.tar.gz", &gzip_of(&tar))]);
    let (directory, result) = unpack_fixture(&package);
    let error: ToolchainError = result.expect_err("the absolute path is refused");
    assert!(
        refusal_text(&error).contains("absolute path"),
        "{}",
        refusal_text(&error)
    );
    assert!(!directory.path().join("into").join(DEB_BIN).exists());
}

#[test]
fn a_link_that_points_outside_is_refused() {
    let link: Member<'_> = Member {
        name: "usr/local/link",
        mode: 0o777,
        flag: b'2',
        data: Vec::new(),
        link: "../../../../etc/passwd",
    };
    let tar: Vec<u8> = tar_of(&[a_file(DEB_PROGRAM, 0o755, b"program"), link]);
    let package: Vec<u8> = ar_archive(&[("data.tar.gz", &gzip_of(&tar))]);
    let (directory, result) = unpack_fixture(&package);
    let error: ToolchainError = result.expect_err("the outside link is refused");
    assert!(
        refusal_text(&error).contains("leaves the version directory"),
        "{}",
        refusal_text(&error)
    );
    assert!(!directory.path().join("into").join(DEB_BIN).exists());
}

#[test]
fn a_device_member_is_refused() {
    let device: Member<'_> = Member {
        name: "dev/null",
        mode: 0o666,
        flag: b'3',
        data: Vec::new(),
        link: "",
    };
    let tar: Vec<u8> = tar_of(&[a_file(DEB_PROGRAM, 0o755, b"program"), device]);
    let package: Vec<u8> = ar_archive(&[("data.tar.gz", &gzip_of(&tar))]);
    let (directory, result) = unpack_fixture(&package);
    let error: ToolchainError = result.expect_err("the device is refused");
    assert!(
        refusal_text(&error).contains("device or special file"),
        "{}",
        refusal_text(&error)
    );
    assert!(!directory.path().join("into").join(DEB_BIN).exists());
}

#[test]
fn a_setuid_member_is_refused() {
    let tar: Vec<u8> = tar_of(&[a_file(DEB_PROGRAM, 0o4755, b"program")]);
    let package: Vec<u8> = ar_archive(&[("data.tar.gz", &gzip_of(&tar))]);
    let (directory, result) = unpack_fixture(&package);
    let error: ToolchainError = result.expect_err("the setuid bit is refused");
    assert!(
        refusal_text(&error).contains("setuid"),
        "{}",
        refusal_text(&error)
    );
    assert!(!directory.path().join("into").join(DEB_BIN).exists());
}

#[test]
fn a_truncated_member_is_refused() {
    let header: [u8; 512] = tar_header(&Member {
        name: DEB_PROGRAM,
        mode: 0o755,
        flag: b'0',
        data: vec![0; 100],
        link: "",
    });
    let mut tar: Vec<u8> = Vec::new();
    tar.extend_from_slice(&header);
    tar.extend_from_slice(b"short");
    let package: Vec<u8> = ar_archive(&[("data.tar.gz", &gzip_of(&tar))]);
    let (directory, result) = unpack_fixture(&package);
    assert!(result.is_err(), "the truncated tar member is refused");
    assert!(!directory.path().join("into").join(DEB_BIN).exists());
}

#[test]
fn a_second_data_tar_is_refused() {
    let first_tar: Vec<u8> = tar_of(&[a_file(DEB_PROGRAM, 0o755, b"first")]);
    let second_tar: Vec<u8> = tar_of(&[a_file(DEB_PROGRAM, 0o755, b"second")]);
    let package: Vec<u8> = ar_archive(&[
        ("data.tar.gz", &gzip_of(&first_tar)),
        ("data.tar.gz", &gzip_of(&second_tar)),
    ]);
    let (directory, result) = unpack_fixture(&package);
    let error: ToolchainError = result.expect_err("the second data.tar is refused");
    assert!(
        refusal_text(&error).contains("more than one data.tar"),
        "{}",
        refusal_text(&error)
    );
    assert!(!directory.path().join("into").join(DEB_BIN).exists());
}

#[test]
fn a_route_install_publishes_the_named_program_and_its_marker() {
    let content: &[u8] = b"#!/bin/sh\necho 1.2.936.0\n";
    let package: Vec<u8> = a_package(DEB_PROGRAM, content);
    let sha256: String = sha256_hex(&package);
    let mut rig = Rig::new();
    rig.http.serve(DEB_URL, &package);
    let tool: LockedTool = a_deb_tool(DEB_URL, &sha256);
    rig.lock.tools.push(tool.clone());
    install_deb(&rig.context(), &tool).expect("the package installs");
    let directory: PathBuf = tool_install_dir(&rig.scope.toolchain_root, DEB_ID, DEB_VERSION)
        .expect("a version directory");
    assert_eq!(
        fs::read(directory.join(DEB_BIN)).expect("read the program"),
        content
    );
    assert!(is_executable(&directory.join(DEB_BIN)));
    assert!(directory.join(COMPLETE_MARKER).exists());
    assert!(
        !directory.join("usr").exists(),
        "no other member is written"
    );
    let observed = observe_tool(&rig.context(), &tool).expect("the copy is observed");
    assert_eq!(observed, Some(DEB_VERSION.to_string()));
}

#[test]
fn a_download_whose_sum_changed_is_refused_and_installs_nothing() {
    let package: Vec<u8> = a_package(DEB_PROGRAM, b"#!/bin/sh\n");
    let changed_sum: String = sha256_hex(b"another package");
    let mut rig = Rig::new();
    rig.http.serve(DEB_URL, &package);
    let tool: LockedTool = a_deb_tool(DEB_URL, &changed_sum);
    rig.lock.tools.push(tool.clone());
    let error: ToolchainError =
        install_deb(&rig.context(), &tool).expect_err("the changed sum is refused");
    assert!(
        refusal_text(&error).contains("SHA-256 mismatch"),
        "{}",
        refusal_text(&error)
    );
    let directory: PathBuf = tool_install_dir(&rig.scope.toolchain_root, DEB_ID, DEB_VERSION)
        .expect("a version directory");
    assert!(
        !directory.exists(),
        "nothing was installed at the version's name"
    );
}

#[test]
fn an_xz_data_tar_is_read() {
    let content: &[u8] = b"#!/bin/sh
echo xz
";
    let package: Vec<u8> = a_program_compressed_package("xz", "xz", content);
    let (directory, result) = unpack_fixture(&package);
    result.expect("the xz package unpacks");
    let program: PathBuf = directory.path().join("into").join(DEB_BIN);
    assert_eq!(fs::read(program).expect("read the program"), content);
}

#[test]
fn a_zstd_data_tar_is_read() {
    let content: &[u8] = b"#!/bin/sh
echo zstd
";
    let package: Vec<u8> = a_program_compressed_package("zst", "zstd", content);
    let (directory, result) = unpack_fixture(&package);
    result.expect("the zstd package unpacks");
    let program: PathBuf = directory.path().join("into").join(DEB_BIN);
    assert_eq!(fs::read(program).expect("read the program"), content);
}

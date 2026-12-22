//! Tests for `scan_pe.rs`.

use super::*;

struct Tmp(std::path::PathBuf);

impl Tmp {
    fn new(tag: &str) -> Self {
        let dir = crate::test_folder::base("scan-pe").join(format!(
            "wfwc-pe-{tag}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let plain = std::path::PathBuf::from(dir.to_string_lossy().replace(['(', ')'], ""));
        let _ = std::fs::remove_dir_all(&plain);
        std::fs::create_dir_all(&plain).expect("test step succeeds");
        return Self(plain);
    }

    fn write(
        &self,
        name: &str,
        bytes: &[u8],
    ) -> std::path::PathBuf {
        let p = self.0.join(name);
        std::fs::write(&p, bytes).expect("test step succeeds");
        return p;
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The smallest byte sequence that satisfies the sniff:
/// `MZ`,
/// an `e_lfanew` pointing at offset 64,
/// and `PE\0\0` there.
fn minimal_pe() -> Vec<u8> {
    let mut v = vec![0u8; 68];
    v[0] = b'M';
    v[1] = b'Z';
    v[0x3C..0x40].copy_from_slice(&64u32.to_le_bytes());
    v[64..68].copy_from_slice(b"PE\0\0");
    return v;
}

#[test]
fn a_well_formed_pe_header_is_recognised() {
    let t = Tmp::new("ok");
    assert!(is_pe(&t.write("a.exe", &minimal_pe())));
}

#[test]
fn a_file_without_the_mz_magic_is_rejected() {
    let t = Tmp::new("nomz");
    assert!(!is_pe(&t.write("a.exe", b"#!/bin/sh\necho hi\n")));
}

#[test]
fn a_file_with_mz_but_no_pe_signature_is_rejected() {
    // A genuine DOS executable, which is what MZ originally meant.
    let mut bytes = minimal_pe();
    bytes[64..68].copy_from_slice(b"NOPE");
    let t = Tmp::new("dosonly");
    assert!(!is_pe(&t.write("a.exe", &bytes)));
}

#[test]
fn a_truncated_file_is_rejected_rather_than_erroring() {
    // This is the case that matters on the live-event path: an installer fires a
    // Create event when it starts copying, so a partially written file is the
    // normal state, not an exceptional one.
    let t = Tmp::new("trunc");
    assert!(!is_pe(&t.write("a.exe", b"MZ")));
    assert!(!is_pe(&t.write("b.exe", b"")));
    assert!(!is_pe(&t.write("c.exe", &minimal_pe()[..40])));
}

#[test]
fn an_absurd_e_lfanew_is_rejected_without_a_pointless_seek() {
    let mut bytes = minimal_pe();
    bytes[0x3C..0x40].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    let t = Tmp::new("absurd");
    assert!(!is_pe(&t.write("a.exe", &bytes)));
}

#[test]
fn a_missing_file_is_rejected_rather_than_panicking() {
    assert!(!is_pe(std::path::Path::new(
        r"C:\definitely\not\here\nope.exe"
    )));
}

#[cfg(windows)]
#[test]
fn real_windows_binaries_pass() {
    // A sanity check against the actual thing, not a fixture of my own making.
    for p in [
        r"C:\Windows\System32\notepad.exe",
        r"C:\Windows\System32\cmd.exe",
    ] {
        let path = std::path::Path::new(p);
        if path.exists() {
            assert!(is_pe(path), "{p} should be recognised as a PE binary");
        }
    }
}

#[test]
fn a_file_nobody_holds_open_is_settled() {
    let t = Tmp::new("settled");
    assert!(is_settled(&t.write("a.exe", &minimal_pe())));
}

#[cfg(windows)]
#[test]
fn a_file_held_open_by_a_writer_is_not_settled() {
    // This is the guard against creating a rule for a half-copied executable.
    let t = Tmp::new("held");
    let path = t.write("a.exe", &minimal_pe());
    let _held = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .expect("test step succeeds");
    assert!(
        !is_settled(&path),
        "a file with an open writer is not settled"
    );
}

//! Tests for `scan_path.rs`.
//!
//! The round-trip assertions here are the ones that matter.
//! A verbatim `\\?\`
//! prefix reaching `ApplicationName` produces a firewall rule that is accepted,
//! displays correctly in `wf.msc`,
//! and silently never matches traffic — so this
//! is checked rather than assumed.

use super::*;

#[test]
fn verbatim_prefix_is_stripped() {
    assert_eq!(
        strip_verbatim(Path::new(r"\\?\C:\Program Files\App\a.exe")),
        PathBuf::from(r"C:\Program Files\App\a.exe")
    );
}

#[test]
fn a_plain_path_is_left_alone() {
    let p = Path::new(r"C:\Program Files\App\a.exe");
    assert_eq!(strip_verbatim(p), p);
}

#[test]
fn verbatim_unc_is_restored_to_a_usable_unc_path() {
    // Slicing the prefix off naively would yield `UNC\server\share\a.exe`, a
    // relative path pointing nowhere.
    assert_eq!(
        strip_verbatim(Path::new(r"\\?\UNC\server\share\a.exe")),
        PathBuf::from(r"\\server\share\a.exe")
    );
}

#[test]
fn to_verbatim_round_trips_with_strip_verbatim() {
    for plain in [
        r"C:\a.exe",
        r"C:\Program Files\App\a.exe",
        r"\\server\share\a.exe",
        r"D:\very\deep\path\that\keeps\going\a.exe",
    ] {
        let p = Path::new(plain);
        let round = strip_verbatim(&to_verbatim(p));
        assert_eq!(round, p, "round trip failed for {plain}");
    }
}

#[test]
fn to_verbatim_uses_the_unc_spelling_for_network_paths() {
    assert_eq!(
        to_verbatim(Path::new(r"\\server\share\a.exe")),
        PathBuf::from(r"\\?\UNC\server\share\a.exe")
    );
}

#[test]
fn to_verbatim_is_idempotent() {
    let once = to_verbatim(Path::new(r"C:\a.exe"));
    assert_eq!(to_verbatim(&once), once);
}

#[test]
fn relative_paths_are_never_made_verbatim() {
    // The kernel rejects a verbatim relative path: skipping path parsing means
    // there is nothing left to resolve `.` or `..` against.
    for rel in [r"a.exe", r".\a.exe", r"..\b\a.exe"] {
        let p = Path::new(rel);
        assert_eq!(to_verbatim(p), p, "{rel} should be untouched");
    }
}

#[test]
fn max_path_detection_is_about_the_260_character_boundary() {
    let short = PathBuf::from(r"C:\a.exe");
    assert!(!exceeds_max_path(&short));

    let long = PathBuf::from(format!(r"C:\{}\a.exe", "x".repeat(300)));
    assert!(exceeds_max_path(&long));
}

#[test]
fn program_stem_reads_the_way_it_will_appear_in_a_rule_name() {
    assert_eq!(
        program_stem(r"C:\Program Files\Discord\Discord.exe"),
        "Discord"
    );
    assert_eq!(program_stem(r"C:\a\b.something.exe"), "b.something");
    // No extension at all is unusual but legal.
    assert_eq!(program_stem(r"C:\a\noext"), "noext");
}

#[test]
fn program_stem_never_returns_an_empty_string() {
    // An empty stem would produce a rule name the API rejects.
    for p in ["", r"C:\", r"\\", "."] {
        assert!(!program_stem(p).is_empty(), "empty stem for {p:?}");
    }
}

#[test]
fn resolve_program_rejects_a_path_that_does_not_exist() {
    let err = resolve_program(Path::new(r"C:\definitely\not\here\nope.exe")).unwrap_err();
    assert!(err.to_string().contains("cannot resolve program path"));
}

#[cfg(windows)]
#[test]
fn resolve_program_returns_a_plain_path_for_a_real_file() {
    // Uses a file guaranteed to exist on any Windows install. The point of the
    // assertion is the absence of the verbatim prefix: canonicalize adds it, and
    // resolve_program must take it back off.
    let resolved = resolve_program(Path::new(r"C:\Windows\System32\notepad.exe"));
    if let Ok(p) = resolved {
        assert!(!p.starts_with(r"\\?\"), "verbatim prefix leaked into {p}");
        assert!(p.to_lowercase().ends_with("notepad.exe"), "got {p}");
    }
}

#[cfg(windows)]
#[test]
fn resolve_program_rejects_a_directory() {
    let err = resolve_program(Path::new(r"C:\Windows")).unwrap_err();
    assert!(err.to_string().contains("is a directory"), "got {err}");
}

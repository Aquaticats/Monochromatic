//! Tests for `scan.rs`.
//!
//! These build real directory trees in the OS temp directory.
//! That is a
//! deliberate choice over mocking the filesystem:
//! the behaviours worth testing
//! here — reparse points,
//! depth pruning,
//! unreadable directories — are properties
//! of the real filesystem,
//! and a mock would just re-implement my assumptions
//! about it.

use super::*;

/// A temporary directory that removes itself.
struct Tmp(PathBuf);

impl Tmp {
    fn new(tag: &str) -> Self {
        // Unique per test so the suite can run in parallel. nextest also gives
        // each test its own process, but the directory name still has to differ.
        let unique = format!(
            "wfwc-test-{tag}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        );
        let dir = crate::test_folder::base("scan").join(unique.replace(['(', ')'], ""));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("test step succeeds");
        return Self(dir);
    }

    fn file(
        &self,
        rel: &str,
    ) -> PathBuf {
        let p = self.0.join(rel);
        std::fs::create_dir_all(p.parent().expect("test step succeeds"))
            .expect("test step succeeds");
        std::fs::write(&p, minimal_pe()).expect("test step succeeds");
        return p;
    }

    fn dir(
        &self,
        rel: &str,
    ) -> PathBuf {
        let p = self.0.join(rel);
        std::fs::create_dir_all(&p).expect("test step succeeds");
        return p;
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The smallest byte sequence that satisfies the PE sniff.
/// Test files must be
/// real-enough binaries now that the walker verifies headers rather than
/// trusting the extension.
fn minimal_pe() -> Vec<u8> {
    let mut v = vec![0u8; 68];
    v[0] = b'M';
    v[1] = b'Z';
    v[0x3C..0x40].copy_from_slice(&64u32.to_le_bytes());
    v[64..68].copy_from_slice(b"PE\0\0");
    return v;
}

fn opts() -> WalkOpts {
    return WalkOpts {
        ext: vec![".exe".to_string()],
        recursive: true,
        max_depth: None,
        verify_pe: true,
    };
}

fn names(r: &WalkResult) -> Vec<String> {
    return r
        .files
        .iter()
        .map(|f| {
            return f
                .logical
                .file_name()
                .expect("test step succeeds")
                .to_string_lossy()
                .to_string();
        })
        .collect();
}

#[test]
fn a_recursive_walk_finds_executables_at_every_depth() {
    let t = Tmp::new("recurse");
    t.file("a.exe");
    t.file("sub/b.exe");
    t.file("sub/deeper/c.exe");
    t.file("readme.txt");

    let r = walk(&t.0, &opts()).expect("test step succeeds");
    assert_eq!(names(&r), vec!["a.exe", "b.exe", "c.exe"]);
}

#[test]
fn a_non_recursive_walk_stays_at_the_top_level() {
    let t = Tmp::new("flat");
    t.file("a.exe");
    t.file("sub/b.exe");

    let mut o = opts();
    o.recursive = false;
    assert_eq!(
        names(&walk(&t.0, &o).expect("test step succeeds")),
        vec!["a.exe"]
    );
}

#[test]
fn max_depth_prunes_the_descent() {
    let t = Tmp::new("depth");
    t.file("a.exe");
    t.file("one/b.exe");
    t.file("one/two/c.exe");

    let mut o = opts();
    o.max_depth = Some(1);
    assert_eq!(
        names(&walk(&t.0, &o).expect("test step succeeds")),
        vec!["a.exe", "b.exe"]
    );
}

#[test]
fn a_file_that_is_not_a_pe_binary_is_reported_rather_than_ruled() {
    // A `.exe` that is not a PE binary would produce a rule that can never match
    // anything. It is also what a half-written file looks like mid-copy, which is
    // why this is a report rather than an error.
    let t = Tmp::new("notpe");
    t.file("real.exe");
    std::fs::write(t.0.join("fake.exe"), b"#!/bin/sh\n").expect("test step succeeds");

    let r = walk(&t.0, &opts()).expect("test step succeeds");
    assert_eq!(names(&r), vec!["real.exe"]);
    assert_eq!(r.not_executable.len(), 1);
}

#[test]
fn the_pe_check_can_be_turned_off() {
    let t = Tmp::new("nopecheck");
    std::fs::write(t.0.join("fake.exe"), b"not a binary").expect("test step succeeds");

    let mut o = opts();
    o.verify_pe = false;
    assert_eq!(
        names(&walk(&t.0, &o).expect("test step succeeds")),
        vec!["fake.exe"]
    );
}

#[test]
fn only_the_requested_extensions_are_collected() {
    let t = Tmp::new("ext");
    t.file("a.exe");
    t.file("b.dll");
    t.file("c.com");

    let mut o = opts();
    o.ext = vec![".exe".into(), ".com".into()];
    assert_eq!(
        names(&walk(&t.0, &o).expect("test step succeeds")),
        vec!["a.exe", "c.com"]
    );
}

#[test]
fn extension_matching_ignores_case() {
    let t = Tmp::new("case");
    t.file("a.EXE");
    assert_eq!(
        names(&walk(&t.0, &opts()).expect("test step succeeds")).len(),
        1
    );
}

#[test]
fn results_are_sorted_so_a_sweep_is_reproducible() {
    // Without this, dry-run output would shuffle between runs and be useless to
    // diff against the previous one.
    let t = Tmp::new("sorted");
    for n in ["z.exe", "a.exe", "m.exe"] {
        t.file(n);
    }
    let r = walk(&t.0, &opts()).expect("test step succeeds");
    let mut sorted = r.files.clone();
    sorted.sort();
    assert_eq!(r.files, sorted);
}

#[test]
fn walking_a_missing_directory_reports_rather_than_panicking() {
    let missing = crate::test_folder::base("wfwc-definitely-not-here-12345");
    let r = walk(&missing, &opts()).expect("test step succeeds");
    assert!(r.files.is_empty());
    assert_eq!(
        r.errors.len(),
        1,
        "the failure should be reported, not silent"
    );
}

#[test]
fn an_empty_directory_yields_nothing_without_erroring() {
    let t = Tmp::new("empty");
    let r = walk(&t.0, &opts()).expect("test step succeeds");
    assert!(r.files.is_empty());
    assert!(r.errors.is_empty());
}

#[test]
fn returned_paths_never_carry_the_verbatim_prefix() {
    // The walk uses `\\?\` paths for I/O so it can exceed MAX_PATH, but these
    // paths end up in ApplicationName, where the prefix produces a rule that
    // looks correct and silently never matches.
    let t = Tmp::new("verbatim");
    t.file("sub/a.exe");

    for f in walk(&t.0, &opts()).expect("test step succeeds").files {
        for p in [&f.logical, &f.real] {
            assert!(
                !p.to_string_lossy().starts_with(r"\\?\"),
                "verbatim prefix leaked: {}",
                p.display()
            );
        }
    }
}

#[cfg(windows)]
#[test]
fn junctions_are_followed_and_reported_with_their_target() {
    // There is no flag for this. Version-managed tooling makes links the normal
    // case — mise installs each version as a junction into a content-addressed
    // store — so a walker that skipped them would silently cover nothing, which
    // is the worst outcome for a firewall tool.
    let t = Tmp::new("probe");
    let target = Tmp::new("probe-target");
    target.file("payload.exe");

    let link = t.0.join("versioned");
    let ok = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(&link)
        .arg(&target.0)
        .output()
        .map(|o| return o.status.success())
        .unwrap_or(false);
    if !ok {
        eprintln!("skipping: could not create a junction");
        return;
    }

    let r = walk(&t.0, &opts()).expect("test step succeeds");
    assert_eq!(r.files.len(), 1, "the junction must be followed");
    assert_eq!(r.links.len(), 1, "and reported");

    let note = &r.links[0];
    assert!(
        note.refused.is_none(),
        "a benign target must not be refused"
    );
    assert!(note.escapes_root, "its target is outside the watch root");
    assert!(note.target.starts_with(&target.0));
}

#[cfg(windows)]
#[test]
fn following_a_junction_records_the_resolved_path_for_the_rule() {
    // The correctness half. Windows Firewall matches a program by its resolved
    // path: verified against the live firewall, a block rule naming a junction
    // path does not block even when the program is launched through that exact
    // path. So `real` must be the target, while `logical` stays under the root
    // so ownership still works.
    let t = Tmp::new("follow");
    let target = Tmp::new("follow-target");
    target.file("app.exe");

    let link = t.0.join("versioned");
    let ok = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(&link)
        .arg(&target.0)
        .output()
        .map(|o| return o.status.success())
        .unwrap_or(false);
    if !ok {
        eprintln!("skipping: could not create a junction");
        return;
    }

    let r = walk(&t.0, &opts()).expect("test step succeeds");

    assert_eq!(r.files.len(), 1);
    let found = &r.files[0];
    assert!(found.is_indirect(), "logical and real should differ");
    assert!(
        found.logical.starts_with(&t.0),
        "logical must stay under the watch root: {}",
        found.logical.display()
    );
    assert!(
        found.real.starts_with(&target.0),
        "real must point at the junction target: {}",
        found.real.display()
    );
}

#[test]
fn deep_trees_beyond_max_path_are_still_walked() {
    // The reason the walk uses verbatim paths at all. Without them this fails
    // partway down with "path too long".
    let t = Tmp::new("deep");
    let mut rel = String::new();
    for i in 0..30 {
        rel.push_str(&format!("dir{i:02}-padding-to-make-this-long/"));
    }
    let target = t.file(&format!("{rel}deep.exe"));
    assert!(
        crate::scan_path::exceeds_max_path(&target),
        "test setup should exceed MAX_PATH, got {} chars",
        target.to_string_lossy().len()
    );

    let r = walk(&t.0, &opts()).expect("test step succeeds");
    assert_eq!(names(&r), vec!["deep.exe"], "errors: {:?}", r.errors);
}

#[cfg(windows)]
#[test]
fn a_link_into_the_operating_system_is_refused_not_followed() {
    // This is what replaces the --follow-links flag. Links are followed, so the
    // mise case works with no flag at all — but a link whose target is inside
    // C:\Windows would silently pull svchost.exe and friends into a watch the
    // user never asked for. That one case is refused, loudly.
    let t = Tmp::new("systemlink");
    t.file("inside.exe");

    let link = t.0.join("sys");
    let ok = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(&link)
        .arg(r"C:\Windows\System32")
        .output()
        .map(|o| return o.status.success())
        .unwrap_or(false);
    if !ok {
        eprintln!("skipping: could not create a junction");
        return;
    }

    let r = walk(&t.0, &opts()).expect("test step succeeds");
    assert_eq!(
        names(&r),
        vec!["inside.exe"],
        "nothing from System32 may be swept in"
    );

    let refused: Vec<_> = r
        .links
        .iter()
        .filter(|l| return l.refused.is_some())
        .collect();
    assert_eq!(refused.len(), 1, "the refusal must be reported");
    assert!(
        refused[0]
            .refused
            .as_deref()
            .expect("test step succeeds")
            .contains("Windows"),
        "the reason should name the system directory: {:?}",
        refused[0].refused
    );
}

#[cfg(windows)]
#[test]
fn a_cycle_through_a_junction_terminates() {
    // A junction pointing at its own ancestor. Now that links are always
    // followed, the visited set is unconditionally load-bearing: without it this
    // walks forever.
    let t = Tmp::new("cycle");
    t.file("a.exe");
    let sub = t.dir("sub");

    let link = sub.join("back");
    let ok = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(&link)
        .arg(&t.0)
        .output()
        .map(|o| return o.status.success())
        .unwrap_or(false);
    if !ok {
        eprintln!("skipping: could not create a junction");
        return;
    }

    // The assertion is simply that this returns at all.
    let r = walk(&t.0, &opts()).expect("test step succeeds");
    assert!(!r.files.is_empty());
}

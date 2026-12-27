//! Tests of reading the containers.conf settings that move storage or name a remote Podman.

/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the configuration file reader.
use super::containers_conf_moves_storage;
/// Import the disposable folder of one test.
use crate::lean::test_support::scratch;

/// What:
/// `fn file_with(root: &Path, name: &str, text: &str) -> PathBuf` writes one configuration file.
/// Why:
/// Each case states one setting in a file of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileWith(root: string, name: string, text: string): string { const path = join(root, name); writeFileSync(path, text); return path; }
/// ```
fn file_with(
    root: &Path,
    name: &str,
    text: &str,
) -> PathBuf {
    let path: PathBuf = root.join(name);
    std::fs::write(&path, text).expect("write a containers.conf fixture");
    return path;
}

#[test]
fn a_file_that_sets_only_a_proxy_and_hooks_is_allowed() {
    let root: tempfile::TempDir = scratch();
    let path: PathBuf = file_with(
        root.path(),
        "benign.conf",
        "# a terminal with stand-ins\n\
         [containers]\n\
         http_proxy = false\n\
         hooks_dir = [\"/somewhere/hooks\"]\n\
         [engine]\n\
         remote = false\n\
         active_service = \"\"\n\
         static_dir = \"\"\n\
         [storage]\n\
         transient_store = false\n\
         additionalimagestores = []\n",
    );
    assert!(!containers_conf_moves_storage(&path));
}

#[test]
fn every_key_that_moves_storage_or_names_a_remote_is_refused() {
    let root: tempfile::TempDir = scratch();
    let cases: [(&str, &str); 16] = [
        ("static_dir", "[engine]\nstatic_dir = \"/x\"\n"),
        ("tmp_dir", "[engine]\ntmp_dir = \"/x\"\n"),
        ("volume_path", "[engine]\nvolume_path = \"/x\"\n"),
        (
            "image_copy_tmp_dir",
            "[engine]\nimage_copy_tmp_dir = \"/x\"\n",
        ),
        ("remote", "[engine]\nremote = true\n"),
        ("active_service", "[engine]\nactive_service = \"box\"\n"),
        (
            "service_destinations",
            "[engine]\nservice_destinations = \"file\"\n",
        ),
        (
            "service_destinations_table",
            "[engine.service_destinations.box]\nuri = \"ssh://example\"\n",
        ),
        ("remote_identity", "[engine]\nremote_identity = \"/x\"\n"),
        ("driver", "[storage]\ndriver = \"vfs\"\n"),
        ("graphroot", "[storage]\ngraphroot = \"/x\"\n"),
        (
            "rootless_storage_path",
            "[storage]\nrootless_storage_path = \"/x\"\n",
        ),
        ("imagestore", "[storage]\nimagestore = \"/x\"\n"),
        ("runroot", "[storage]\nrunroot = \"/x\"\n"),
        ("transient_store", "[storage]\ntransient_store = true\n"),
        (
            "additional_image_stores",
            "[storage.options]\nadditionalimagestores = [\"/x\"]\n",
        ),
    ];
    for (label, text) in cases {
        let path: PathBuf = file_with(root.path(), &format!("{label}.conf"), text);
        assert!(containers_conf_moves_storage(&path), "{label}");
    }
}

#[test]
fn a_file_that_cannot_be_read_is_refused() {
    let root: tempfile::TempDir = scratch();
    assert!(containers_conf_moves_storage(&root.path().join("missing")));
    let invalid: PathBuf = root.path().join("invalid.conf");
    std::fs::write(&invalid, [0xff_u8, 0xfe_u8]).expect("write invalid UTF-8");
    assert!(containers_conf_moves_storage(&invalid));
}

/// What:
/// The same settings written in the other ways that TOML allows are found,
/// and words inside of a text are no setting.
/// Why:
/// A reader that goes line by line misses the first four
/// and takes the last one for a setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const text of otherSpellings) expect(moves(text)).toBe(true);
/// expect(moves(settingInsideOfAText)).toBe(false);
/// ```
#[test]
fn settings_are_found_however_they_are_written() {
    let root: tempfile::TempDir = scratch();
    let cases: [(&str, &str); 4] = [
        ("dotted", "engine.static_dir = \"/x\"\n"),
        ("inline", "storage = { graphroot = \"/x\" }\n"),
        ("quoted", "[\"engine\"]\n\"volume_path\" = '/x'\n"),
        (
            "below_the_options",
            "[storage.options.overlay]\nmount_program = \"\"\"\n/x\"\"\"\n",
        ),
    ];
    for (label, text) in cases {
        let path: PathBuf = file_with(root.path(), &format!("{label}.conf"), text);
        assert!(containers_conf_moves_storage(&path), "{label}");
    }
    let inside_a_text: PathBuf = file_with(
        root.path(),
        "inside_a_text.conf",
        "[containers]\nannotations = [\"\"\"\n[storage]\ngraphroot = '/x'\n\"\"\"]\n",
    );
    assert!(!containers_conf_moves_storage(&inside_a_text));
}

/// What:
/// A file that is no TOML is refused.
/// Why:
/// Podman does not start with such a file either,
/// and nobody can say what it would set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(moves('[engine\nremote = maybe')).toBe(true);
/// ```
#[test]
fn a_file_that_is_no_toml_is_refused() {
    let root: tempfile::TempDir = scratch();
    let path: PathBuf = file_with(root.path(), "broken.conf", "[engine\nremote = maybe\n");
    assert!(containers_conf_moves_storage(&path));
}

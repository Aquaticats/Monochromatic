//! What:
//!  A first boot,
//!  a replacement seen through an old descriptor and damaged cost records.
//! Why:
//!  A missed charge must be diagnosable without following a link or blocking on a pipe.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(readWindow(folder, now)).toEqual(next);
//! ```

use super::super::pass_budget_record::charge;
use super::{
    Duration,
    File,
    MODE,
    NAME,
    Read,
    STAGING,
    SweepsFolder,
    Window,
    maximum_line_bytes,
    read_window,
    save_window,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use std::fs;
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
    symlink,
};

/// The fixture starts with one completed pass.
const TICK: Duration = Duration::from_millis(1);

/// A single disposable folder per case.
fn prepared(name: &str) -> SweepsFolder {
    let folder = SweepsFolder::at(
        fixture(name).join("sweeps"),
        rustix::process::geteuid().as_raw(),
    );
    folder.prepare().expect("the control owns the sweep folder");
    return folder;
}

#[test]
fn replacing_a_complete_charge_keeps_the_old_descriptor_and_the_required_mode() {
    let folder = prepared("pass-time-replacement");
    let path = folder.directory().join(NAME);
    assert_eq!(read_window(&folder, TICK), Ok(None));
    let first: Window = charge(None, TICK, TICK, TICK);
    fs::write(folder.directory().join(STAGING), "interrupted")
        .expect("plant a killed writer's partial record");
    save_window(&folder, &first).expect("replace a killed writer's entry");
    assert_eq!(read_window(&folder, TICK), Ok(Some(first.clone())));
    let mut held = File::open(&path).expect("hold the first whole account open");
    let end: Duration = TICK + TICK;
    let second: Window = charge(Some(first.clone()), end, end, TICK);
    save_window(&folder, &second).expect("replace a whole record");
    assert_eq!(read_window(&folder, end), Ok(Some(second)));
    let metadata = fs::metadata(&path).expect("inspect the replacement");
    assert_eq!(metadata.mode() & 0o7777, MODE);
    assert_eq!(metadata.uid(), folder.owner);
    let mut old = String::new();
    held.read_to_string(&mut old).expect("read the first inode");
    assert_eq!(old, first.line());
    assert!(!folder.directory().join(STAGING).exists());
}

#[test]
fn an_account_with_the_wrong_owner_mode_size_or_text_never_counts() {
    let folder = prepared("pass-time-damage");
    let path = folder.directory().join(NAME);
    let first = charge(None, TICK, TICK, TICK);
    save_window(&folder, &first).expect("store a correct record");
    let another = SweepsFolder::at(
        folder.directory().to_path_buf(),
        folder.owner.wrapping_add(1),
    );
    assert!(
        read_window(&another, TICK)
            .expect_err("a foreign owner")
            .contains("owner")
    );
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).expect("make the record private");
    assert!(
        read_window(&folder, TICK)
            .expect_err("private mode")
            .contains("mode")
    );
    save_window(&folder, &first).expect("restore the mode");
    fs::write(&path, "partial").expect("plant an incomplete account");
    assert!(
        read_window(&folder, TICK)
            .expect_err("incomplete")
            .contains("v1")
    );
    fs::write(&path, vec![b' '; maximum_line_bytes() as usize + 1])
        .expect("plant one byte too many");
    assert!(
        read_window(&folder, TICK)
            .expect_err("oversize")
            .contains("exceeds")
    );
}

#[test]
fn neither_a_link_nor_a_directory_can_serve_as_the_account() {
    let folder = prepared("pass-time-entries");
    let first = charge(None, TICK, TICK, TICK);
    let path = folder.directory().join(NAME);
    let target = folder.directory().join("untouched");
    fs::write(&target, first.line()).expect("plant another account");
    fs::set_permissions(&target, fs::Permissions::from_mode(MODE)).expect("set the account mode");
    symlink(&target, &path).expect("link to the correct bytes");
    assert!(read_window(&folder, TICK).is_err());
    fs::remove_file(&path).expect("remove the fixture link");
    fs::create_dir(&path).expect("plant a directory");
    assert!(read_window(&folder, TICK).is_err());
    assert!(save_window(&folder, &first).is_err());
    assert!(!folder.directory().join(STAGING).exists());
    assert_eq!(
        fs::read_to_string(&target).expect("read the link target"),
        first.line()
    );
}

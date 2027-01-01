//! What:
//!  Controls of the fixture root's escape from a folder marked by `CACHEDIR.TAG`.
//! Why:
//!  The container's Cargo `target` folder carries the marker,
//!  and fixtures below it would make the Git guard exempt a test repository.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(fixtureRootOutsideMarkedFolders(join(marked, 'test-fixtures'))).toBe(join(parent, 'test-fixtures'));
//! ```

/// Import the mover under test.
use super::fixture_root_outside_marked_folders;
/// Import a disposable folder and its remover.
use crate::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
/// Import the owned path type.
use std::path::{
    Path,
    PathBuf,
};

/// The signature a `CACHEDIR.TAG` file carries.
const SIGNATURE: &[u8] = b"Signature: 8a477f597d28d172789f06886806bc55";

/// A root below a marked folder moves beside the marked folder.
#[test]
fn a_root_below_a_marked_folder_moves_beside_it() {
    let root: PathBuf = fixture("marked-cache-root");
    let parent: PathBuf = root.join("parent");
    let marked: PathBuf = parent.join("cache");
    std::fs::create_dir_all(marked.as_path()).expect("marked folder");
    std::fs::write(marked.join("CACHEDIR.TAG"), SIGNATURE).expect("marker");
    let wanted: PathBuf = marked.join("test-fixtures");
    assert_eq!(
        fixture_root_outside_marked_folders(wanted),
        parent.join("test-fixtures")
    );
    // A root with no marked folder above it is unchanged.
    let plain: PathBuf = parent.join("plain");
    assert_eq!(fixture_root_outside_marked_folders(plain.clone()), plain);
    remove(root.as_path());
}

/// A marker with other bytes or a marker that is a folder moves nothing.
#[test]
fn an_invalid_marker_moves_nothing() {
    let root: PathBuf = fixture("invalid-cache-root");
    for (name, make_marker) in [
        (
            "other-bytes",
            (|folder: &Path| {
                std::fs::write(folder.join("CACHEDIR.TAG"), b"other bytes").expect("marker");
            }) as fn(&Path),
        ),
        ("folder", |folder: &Path| {
            std::fs::create_dir(folder.join("CACHEDIR.TAG")).expect("marker folder");
        }),
    ] {
        let marked: PathBuf = root.join(name);
        std::fs::create_dir_all(marked.as_path()).expect("marked folder");
        make_marker(marked.as_path());
        let wanted: PathBuf = marked.join("test-fixtures");
        assert_eq!(fixture_root_outside_marked_folders(wanted.clone()), wanted);
    }
    remove(root.as_path());
}

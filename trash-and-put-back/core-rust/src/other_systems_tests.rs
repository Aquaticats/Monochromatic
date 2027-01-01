//! Which failure each refusal of the `trash` crate is.
//! No trash is touched.

use super::*;

/// The crate's error for a system refusal at a path.
#[cfg(all(unix, not(target_os = "ios"), not(target_os = "android")))]
fn refused_at(
    path: &str,
    kind: std::io::ErrorKind,
) -> trash::Error {
    return trash::Error::FileSystem {
        path: path.into(),
        source: std::io::Error::from(kind),
    };
}

#[test]
fn a_file_that_left_meanwhile_is_gone() {
    let missing = Path::new("/nonexistent-trash-test-folder/a.wav");
    let told = move_failure(
        missing,
        &trash::Error::Unknown {
            description: "x".to_string(),
        },
    );
    assert_eq!(told, MoveFailure::Gone);
}

#[cfg(all(unix, not(target_os = "ios"), not(target_os = "android")))]
#[test]
fn a_refusal_at_the_files_folder_is_not_allowed() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    for kind in [
        std::io::ErrorKind::PermissionDenied,
        std::io::ErrorKind::ReadOnlyFilesystem,
    ] {
        assert_eq!(
            move_failure(&here, &refused_at("/music/a.wav", kind)),
            MoveFailure::NotAllowed
        );
    }
}

#[cfg(all(unix, not(target_os = "ios"), not(target_os = "android")))]
#[test]
fn a_refusal_at_a_trash_folder_is_no_trash() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let told = move_failure(
        &here,
        &refused_at("/drive/.Trash-1000", std::io::ErrorKind::PermissionDenied),
    );
    assert_eq!(told, MoveFailure::NoTrash);
}

#[test]
fn a_taken_name_is_told_apart_from_other_refusals() {
    let collision = trash::Error::RestoreCollision {
        path: "/music/a.wav".into(),
        remaining_items: Vec::new(),
    };
    assert_eq!(put_back_failure(&collision), PutBackFailure::NameTaken);
    let other = trash::Error::Unknown {
        description: "x".to_string(),
    };
    assert!(matches!(put_back_failure(&other), PutBackFailure::Other(_)));
}

#[test]
fn a_file_moved_without_a_way_back_says_the_place_is_unknown() {
    let trashed = Trashed::without_a_way_back("/nonexistent-trash-test-folder/a.wav".into());
    assert!(!trashed.can_put_back());
    assert_eq!(crate::put_back(&trashed), Err(PutBackFailure::PlaceUnknown));
}

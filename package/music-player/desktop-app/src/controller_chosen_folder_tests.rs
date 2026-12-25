//! A folder that was chosen is what the next start asks for,
//! also after a run that never got to quit.

use std::path::{
    Path,
    PathBuf,
};

use super::*;

/// What:
///     A test of the saved record:
///     the folder is replaced and the old folder's track goes with it.
/// Why:
///     The next start restores from exactly this record.
#[test]
fn a_chosen_folder_replaces_the_saved_one_and_forgets_its_track() {
    let portal: &Path = Path::new("/run/user/1000/doc/a1b2c3d4/Elsewhere");
    let stored: Session = Session {
        source_root: Some(PathBuf::from("/home/someone/Music")),
        selected: Some(PathBuf::from("album/one.flac")),
        position_secs: 12.0,
        last_place: Some(crate::session::PlaceByHash {
            track: "00ff".to_owned(),
            position_secs: 12.0,
            written_at_nanos: 1,
        }),
        volume: 0.5,
        ..Session::default()
    };
    let next: Session = session_naming_the_folder(stored, portal).expect("another folder is saved");
    assert_eq!(next.source_root.as_deref(), Some(portal));
    assert_eq!(next.selected, None);
    assert_eq!(next.position_secs, 0.0);
    assert_eq!(
        next.last_place, None,
        "a place in the earlier folder is none in this one"
    );
    assert_eq!(next.volume, 0.5);
    assert!(
        session_naming_the_folder(next, portal).is_none(),
        "the same folder is not written again"
    );
}

/// The whole path through the session file.
#[test]
fn a_chosen_folder_is_saved_before_the_quit() {
    crate::session::disposable_session_path();
    let portal: PathBuf = PathBuf::from("/run/user/1000/doc/a1b2c3d4/Elsewhere");
    let controller: Controller = Controller::new(
        Box::new(|_| {}),
        None,
        crate::peakcache::CacheHandle::open_degraded(),
    );
    controller.keep_a_chosen_folder(&portal);
    assert_eq!(Session::load().source_root, Some(portal));
}

//! The header never hides the name of the displayed file while the folder can give way.

/// The function under test and its split.
use super::{
    parts,
    show,
};
/// The shared window fixture and a resize that settles.
use crate::native::sidebar_tests::{
    fixture,
    resize,
    settle,
};

#[test]
fn a_path_is_cut_behind_its_last_separator() {
    for path in ["/home/a/main.rs", "main.rs", "/main.rs", "/home/a/", ""] {
        let (folder, name) = parts(path);
        assert_eq!(format!("{folder}{name}"), path);
        assert!(!name.contains('/'), "{name} still holds a folder");
    }
    assert_eq!(parts("/home/a/main.rs").1, "main.rs");
}

#[test]
fn a_long_folder_gives_way_to_the_name() {
    let shared = fixture(6);
    let window = &shared.window;
    let name = "path.d.ts";
    show(
        window,
        &format!("/{}{name}", "long-directory-name/".repeat(60)),
    );
    for (width, height) in [(1100.0, 660.0), (480.0, 320.0)] {
        resize(window, width, height);
        settle(window);
        assert_eq!(
            window.get_file_name_width(),
            window.get_file_name_wanted_width(),
            "the name is cut in a window {width} wide"
        );
        assert!(
            window.get_file_folder_width() < window.get_file_folder_wanted_width(),
            "the control folder is not longer than the header"
        );
    }
}

#[test]
fn a_short_path_is_shown_whole() {
    let shared = fixture(6);
    let window = &shared.window;
    show(window, "/a/main.rs");
    settle(window);
    assert_eq!(
        window.get_file_folder_width(),
        window.get_file_folder_wanted_width()
    );
    assert_eq!(
        window.get_file_name_width(),
        window.get_file_name_wanted_width()
    );
}

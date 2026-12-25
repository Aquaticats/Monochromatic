// Unit tests for `crate::pane`. Exempt from require-rustdoc/max-lines because the file name ends
// in `_tests.rs`.

use std::path::Path;

#[cfg(unix)]
use std::{
    ffi::OsString,
    os::unix::ffi::OsStringExt,
    path::PathBuf,
};

use super::preview_file_name;

#[test]
fn preview_file_name_keeps_the_final_path_segment() {
    assert_eq!(
        preview_file_name(Path::new("/photos/photo.png")),
        "photo.png"
    );
}

#[cfg(unix)]
#[test]
fn preview_file_name_is_lossy_for_non_utf8_names() {
    let name = OsString::from_vec(vec![b'b', 0xff, b'.', b't', b'x', b't']);
    let path = PathBuf::from("/photos").join(name);
    assert_eq!(preview_file_name(&path), "b\u{FFFD}.txt");
}

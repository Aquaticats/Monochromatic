//! Controls for following links.

/// What:
///     `super::real_path_text` is the function under test.
/// Why:
///     Both tests ask it about a folder made for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realPathText } from './real_path.ts';
/// ```
use super::real_path_text;

/// A folder behind a link gives the folder the link leads to,
/// and a path with nothing there gives an error and no guess.
#[test]
fn a_link_gives_the_place_it_leads_to() {
    // `env!` puts the folder of this crate into the program while it is built,
    // and `target` in it is where everything goes that only building and testing needs.
    let folder: std::path::PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-scratch")
        .join(format!("real-path-{}", std::process::id()));
    let place: std::path::PathBuf = folder.join("place");
    let link: std::path::PathBuf = folder.join("link");
    std::fs::create_dir_all(place.as_path()).expect("make the folder");
    std::os::unix::fs::symlink(place.as_path(), link.as_path()).expect("make the link");
    let expected: String = std::fs::canonicalize(place.as_path())
        .expect("the folder is there")
        .to_string_lossy()
        .into_owned();
    let found: String = real_path_text(&link.to_string_lossy()).expect("the link leads somewhere");
    let missing = real_path_text(&folder.join("nothing").to_string_lossy());
    std::fs::remove_dir_all(folder.as_path()).expect("remove what the test made");
    assert_eq!(found, expected);
    assert!(missing.is_err());
}

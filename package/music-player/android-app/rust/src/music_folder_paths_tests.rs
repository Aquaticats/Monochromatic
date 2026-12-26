//! Host tests of prefix translation between opened-folder and cache-root paths.

use super::{
    to_cache_path,
    to_opened_path,
};

/// A path with no prefix passes through into both directions unchanged.
#[test]
fn empty_prefix_keeps_paths_both_ways() {
    let path = b"Accent \xC3\xA9/100% Real: Mix.flac";
    assert_eq!(to_cache_path(b"", path), path.to_vec());
    assert_eq!(to_opened_path(b"", path), Some(path.to_vec()));
}

/// Percent signs,
/// colons,
/// slashes inside a name segment and non-ASCII bytes survive prefix translation.
#[test]
fn special_characters_survive_prefix_translation_both_ways() {
    let prefix = "Albüm 50%: live/日本語".as_bytes();
    let relative = "01 100% Real: Mix/élan.flac".as_bytes();
    let cache_path = to_cache_path(prefix, relative);
    assert!(cache_path.starts_with(prefix));
    assert!(cache_path.ends_with(relative));
    assert_eq!(to_opened_path(prefix, &cache_path), Some(relative.to_vec()));
}

/// A sibling folder whose name starts with the prefix is outside the opened folder.
#[test]
fn sibling_with_prefix_name_is_outside_the_opened_folder() {
    let prefix = b"Artist";
    assert_eq!(to_opened_path(prefix, b"Artist2/1.flac"), None);
    assert_eq!(to_opened_path(prefix, b"Other/1.flac"), None);
    assert_eq!(
        to_opened_path(prefix, b"Artist/1.flac"),
        Some(b"1.flac".to_vec())
    );
    assert_eq!(to_opened_path(prefix, b"Artist"), Some(Vec::new()));
}

//! Controls for the plain Git LFS pointer the removal proof reads.

use super::*;

/// A valid object name.
const OID: &str = "4d7a214614ab2935c943f9e0ff69d22eadbb8f32b1258daaa5e2ca24d17e2393";

/// The canonical pointer text for an object of `size` bytes.
fn pointer(size: &str) -> String {
    return format!("version https://git-lfs.github.com/spec/v1\noid sha256:{OID}\nsize {size}\n");
}

/// Only the exact three lines `git-lfs` writes are a plain pointer,
/// which names its content and its length.
/// Spellings `git-lfs` also reads are not plain.
#[test]
fn only_the_form_git_lfs_writes_is_a_plain_pointer() {
    assert_eq!(
        plain_pointer(pointer("12345").as_bytes()),
        Some(PlainPointer {
            oid: OID.to_owned(),
            size: 12345,
        })
    );
    let other_version: String = pointer("5").replace(
        "https://git-lfs.github.com/spec/v1",
        "https://hawser.github.com/spec/v1",
    );
    for text in [
        pointer("12345").trim_end().to_owned(),
        pointer("12345").replace('\n', "\r\n"),
        format!("{}\n", pointer("5")),
        format!("\n{}", pointer("5")),
        format!("{}ext-0-foo sha256:{OID}\n", pointer("5")),
        pointer("+7"),
        pointer("07"),
        pointer("0"),
        pointer(""),
        pointer("99999999999999999999"),
        pointer("5").replace("sha256:4d", "sha256:4D"),
        pointer("5").replace("size ", "bytes "),
        other_version,
        String::new(),
    ] {
        assert_eq!(plain_pointer(text.as_bytes()), None, "{text:?}");
    }
}

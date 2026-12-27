//! What:
//! Reading the list of certificates of an image safely.
//! Why:
//! An image is a stranger,
//! and its list must not become a way to read another file or fill the memory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('certificate lists for a container', () => {});
//! ```

/// What:
/// Files,
/// folders and links.
/// Why:
/// Each test makes an image folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, symlinkSync, writeFileSync } from 'node:fs';
/// ```
use std::{
    fs,
    os::unix::fs::{
        PermissionsExt,
        symlink,
    },
    path::{
        Path,
        PathBuf,
    },
};

/// What:
/// A folder for one test that is deleted when it ends.
/// Why:
/// The tests need folders that are theirs alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The functions and the limit under test.
/// Why:
/// The tests call them with folders of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IMAGE_LIST_LIMIT, listsForAnImage, makeFolderWithLists } from './certificate_lists_for_a_container.ts';
/// ```
use super::{
    TheTwoLists,
    folder_base,
    IMAGE_LIST_LIMIT,
    lists_for_an_image,
    make_folder_with_lists,
};

/// What:
/// The files outside of the image.
/// Why:
/// The two lists that the installation made.
fn the_files() -> (PathBuf, PathBuf) {
    let folder: PathBuf = fixture("certificate-lists-files");
    let ours: PathBuf = folder.join("ours.pem");
    let computer: PathBuf = folder.join("computer.pem");
    fs::write(&ours, b"OURS\n").expect("writes");
    fs::write(&computer, b"COMPUTER\nOURS\n").expect("writes");
    return (ours, computer);
}

/// What:
/// A list file in an image at the first usual name.
/// Why:
/// Every test puts something at that name.
fn a_list_path(root: &Path) -> PathBuf {
    let path: PathBuf = root.join("etc/ssl/certs/ca-certificates.crt");
    fs::create_dir_all(path.parent().expect("has a folder")).expect("makes folders");
    return path;
}

/// An image with a list gets its list and then ours.
/// An image without one gets the list of this computer.
#[test]
fn the_image_list_counts_when_there_is_one() {
    let (ours, computer) = the_files();
    for (image, expected) in [
        (Some(&b"IMAGE\n"[..]), b"IMAGE\nOURS\n".as_slice()),
        (None, b"COMPUTER\nOURS\n".as_slice()),
    ] {
        let root: PathBuf = fixture("certificate-lists-image");
        fs::create_dir_all(root.join("etc/ssl/certs")).expect("makes folders");
        if let Some(bytes) = image {
            fs::write(a_list_path(&root), bytes).expect("writes");
        }
        let lists = lists_for_an_image(&root, &ours, &computer).expect("can be read");
        assert_eq!(lists.ours, b"OURS\n");
        assert_eq!(lists.all_and_ours, expected);
    }
}

/// A link to a magic file,
/// a link to a file of this computer,
/// a link to a folder,
/// a folder and a list that is too large are refused.
#[test]
fn a_strange_list_is_refused() {
    let (ours, computer) = the_files();
    let outside_folder: PathBuf = fixture("certificate-lists-outside-folder");
    for kind in [
        "magic-link",
        "computer-file",
        "link-to-folder",
        "folder",
        "large",
    ] {
        let root: PathBuf = fixture(&format!("certificate-lists-{kind}"));
        let path: PathBuf = a_list_path(&root);
        match kind {
            "magic-link" => symlink("/proc/self/mem", &path).expect("links"),
            "computer-file" => symlink("/etc/passwd", &path).expect("links"),
            "link-to-folder" => symlink(&outside_folder, &path).expect("links"),
            "folder" => fs::create_dir(&path).expect("makes a folder"),
            _ => fs::write(&path, vec![b'x'; usize::try_from(IMAGE_LIST_LIMIT).expect("fits") + 1])
                .expect("writes"),
        }
        let problem = lists_for_an_image(&root, &ours, &computer).expect_err("is refused");
        assert!(
            problem.contains("ordinary file") || problem.contains("more than"),
            "{kind}: {problem}"
        );
    }
}

/// The folder has both lists and every program may read them.
/// The folder keeping them has the right permissions,
/// the same lists reuse it,
/// and other lists make another folder.
#[test]
fn the_folder_holds_both_lists() {
    let base: PathBuf = fixture("certificate-lists-folder");
    let ours: Vec<u8> = vec![b'o'; 733];
    let all: Vec<u8> = vec![b'a'; 1024];
    let lists = TheTwoLists {
        ours: ours.clone(),
        all_and_ours: all.clone(),
    };
    let folder: PathBuf = make_folder_with_lists(&base, &lists).expect("can be made");
    assert_eq!(make_folder_with_lists(&base, &lists).expect("is reused"), folder);
    assert_eq!(fs::read_dir(&base).expect("reads").count(), 1);
    assert_eq!(fs::read(folder.join("ours.pem")).expect("reads"), ours);
    assert_eq!(
        fs::read(folder.join("all-and-ours.pem")).expect("reads"),
        all
    );
    let mode = |path: &Path| return fs::metadata(path).expect("exists").permissions().mode() & 0o777;
    assert_eq!(mode(&folder), 0o755);
    assert_eq!(mode(&folder.join("ours.pem")), 0o644);
    assert_eq!(mode(&folder.join("all-and-ours.pem")), 0o644);
    let other: PathBuf = make_folder_with_lists(
        &base,
        &TheTwoLists {
            ours: ours.clone(),
            all_and_ours: b"OTHER\n".to_vec(),
        },
    )
    .expect("can be made");
    assert_ne!(other, folder);
    assert_eq!(fs::read_dir(&base).expect("reads").count(), 2);
}

/// The folder lies under the runtime folder of the person.
#[test]
fn the_folder_is_in_the_runtime_folder() {
    let person: u32 = rustix::process::getuid().as_raw();
    assert_eq!(
        folder_base(person),
        PathBuf::from(format!("/run/user/{person}"))
    );
}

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
/// What:
/// Runs the test binary again for one collision test.
/// Why:
/// The name counter starts at zero in a fresh process,
/// so a folder planted at its name is the one it meets first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// What:
/// A length of time.
/// Why:
/// The sweep keeps folders younger than an hour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::{
    Duration,
    SystemTime,
};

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
    io::Read,
    os::unix::fs::{
        MetadataExt,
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
    IMAGE_LIST_LIMIT,
    TheTwoLists,
    folder_base,
    lists_for_an_image,
    make_folder_for_one_container,
    write_lists,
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
/// a folder and a list that is too large are passed over,
/// and without another list the list of this computer counts.
#[test]
fn a_strange_list_is_passed_over() {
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
            _ => fs::write(
                &path,
                vec![b'x'; usize::try_from(IMAGE_LIST_LIMIT).expect("fits") + 1],
            )
            .expect("writes"),
        }
        let lists = lists_for_an_image(&root, &ours, &computer).expect("can be read");
        assert_eq!(lists.all_and_ours, b"COMPUTER\nOURS\n", "{kind}");
    }
}

/// The folder has both lists and every program may read them.
/// The folder keeping them has the right permissions,
/// and two calls each make a folder of their own.
#[test]
fn the_folder_holds_both_lists() {
    let base: PathBuf = fixture("certificate-lists-folder");
    let ours: Vec<u8> = vec![b'o'; 733];
    let all: Vec<u8> = vec![b'a'; 1024];
    let lists = TheTwoLists {
        ours: ours.clone(),
        all_and_ours: all.clone(),
    };
    let folder: PathBuf = make_folder_for_one_container(&base, &lists).expect("can be made");
    let again: PathBuf = make_folder_for_one_container(&base, &lists).expect("can be made");
    assert_ne!(again, folder);
    assert_eq!(fs::read_dir(&base).expect("reads").count(), 2);
    assert_eq!(fs::read(folder.join("ours.pem")).expect("reads"), ours);
    assert_eq!(
        fs::read(folder.join("all-and-ours.pem")).expect("reads"),
        all
    );
    let mode =
        |path: &Path| return fs::metadata(path).expect("exists").permissions().mode() & 0o777;
    assert_eq!(mode(&folder), 0o755);
    assert_eq!(mode(&folder.join("ours.pem")), 0o644);
    assert_eq!(mode(&folder.join("all-and-ours.pem")), 0o644);
    let other: PathBuf = make_folder_for_one_container(
        &base,
        &TheTwoLists {
            ours: ours.clone(),
            all_and_ours: b"OTHER\n".to_vec(),
        },
    )
    .expect("can be made");
    assert_ne!(other, folder);
    assert_eq!(fs::read_dir(&base).expect("reads").count(), 3);
}

/// The real layouts of Arch,
/// Fedora,
/// Debian and Alpine are read through their links.
#[test]
fn the_real_layouts_of_arch_fedora_debian_and_alpine_are_read() {
    let (ours, computer) = the_files();
    for (distro, expected) in [
        ("arch", b"ARCH\n".as_slice()),
        ("fedora", b"FEDORA\n".as_slice()),
        ("debian", b"DEBIAN\n".as_slice()),
        ("alpine", b"ALPINE\n".as_slice()),
    ] {
        let root: PathBuf = fixture(&format!("certificate-lists-{distro}"));
        match distro {
            "arch" => {
                let target: PathBuf = root.join("etc/ca-certificates/extracted/tls-ca-bundle.pem");
                fs::create_dir_all(target.parent().expect("has a folder")).expect("makes folders");
                fs::write(&target, expected).expect("writes");
                let link: PathBuf = a_list_path(&root);
                symlink("../../ca-certificates/extracted/tls-ca-bundle.pem", &link).expect("links");
            }
            "fedora" => {
                let target: PathBuf = root.join("etc/pki/ca-trust/extracted/pem/tls-ca-bundle.pem");
                fs::create_dir_all(target.parent().expect("has a folder")).expect("makes folders");
                fs::write(&target, expected).expect("writes");
                let link: PathBuf = root.join("etc/pki/tls/certs/ca-bundle.crt");
                fs::create_dir_all(link.parent().expect("has a folder")).expect("makes folders");
                symlink("/etc/pki/ca-trust/extracted/pem/tls-ca-bundle.pem", &link).expect("links");
            }
            "debian" => {
                let bundle: PathBuf = a_list_path(&root);
                fs::write(&bundle, expected).expect("writes");
                let hash_link: PathBuf = root.join("etc/ssl/certs/4a0a...0");
                symlink(
                    "/usr/share/ca-certificates/mozilla/ISRG_Root_X1.pem",
                    &hash_link,
                )
                .expect("links");
            }
            _ => {
                let bundle: PathBuf = a_list_path(&root);
                fs::write(&bundle, expected).expect("writes");
                let alpine_link: PathBuf = root.join("etc/ssl/cert.pem");
                symlink("certs/ca-certificates.crt", &alpine_link).expect("links");
            }
        }
        let lists = lists_for_an_image(&root, &ours, &computer).expect("can be read");
        let mut wanted: Vec<u8> = expected.to_vec();
        wanted.extend_from_slice(b"OURS\n");
        assert_eq!(lists.all_and_ours, wanted, "{distro}");
    }
}

/// A link that leads out of the image or to a magic file is passed over for the next list.
#[test]
fn a_link_out_of_the_image_is_passed_over() {
    let (ours, computer) = the_files();
    let outside: PathBuf = fixture("certificate-lists-outside");
    let outside_file: PathBuf = outside.join("secret.pem");
    fs::write(&outside_file, b"OUTSIDE\n").expect("writes");
    for kind in ["outside", "magic", "loop"] {
        let root: PathBuf = fixture(&format!("certificate-lists-skip-{kind}"));
        let first: PathBuf = a_list_path(&root);
        match kind {
            "outside" => symlink(&outside_file, &first).expect("links"),
            "magic" => symlink("/proc/self/mem", &first).expect("links"),
            _ => symlink(&first, &first).expect("links"),
        }
        let second: PathBuf = root.join("etc/pki/tls/certs/ca-bundle.crt");
        fs::create_dir_all(second.parent().expect("has a folder")).expect("makes folders");
        fs::write(&second, b"SECOND\n").expect("writes");
        let with_second = lists_for_an_image(&root, &ours, &computer).expect("can be read");
        assert_eq!(with_second.all_and_ours, b"SECOND\nOURS\n", "{kind}");
        fs::remove_file(&second).expect("removes");
        let with_computer = lists_for_an_image(&root, &ours, &computer).expect("can be read");
        assert_eq!(with_computer.all_and_ours, b"COMPUTER\nOURS\n", "{kind}");
    }
}

/// A place that is not an ordinary file,
/// is too large or cannot be read is passed over.
#[test]
fn a_place_that_is_no_ordinary_list_is_passed_over() {
    let (ours, computer) = the_files();
    for kind in ["folder", "large", "dangling"] {
        let root: PathBuf = fixture(&format!("certificate-lists-pass-{kind}"));
        let first: PathBuf = a_list_path(&root);
        match kind {
            "folder" => fs::create_dir(&first).expect("makes a folder"),
            "large" => fs::write(
                &first,
                vec![b'x'; usize::try_from(IMAGE_LIST_LIMIT).expect("fits") + 1],
            )
            .expect("writes"),
            _ => symlink("missing-target.pem", &first).expect("links"),
        }
        let second: PathBuf = root.join("etc/pki/tls/certs/ca-bundle.crt");
        fs::create_dir_all(second.parent().expect("has a folder")).expect("makes folders");
        fs::write(&second, b"SECOND\n").expect("writes");
        let with_second = lists_for_an_image(&root, &ours, &computer).expect("can be read");
        assert_eq!(with_second.all_and_ours, b"SECOND\nOURS\n", "{kind}");
        fs::remove_file(&second).expect("removes");
        let with_computer = lists_for_an_image(&root, &ours, &computer).expect("can be read");
        assert_eq!(with_computer.all_and_ours, b"COMPUTER\nOURS\n", "{kind}");
    }
}

/// Each list is replaced in one step,
/// so a reader sees the old list or the new one.
#[test]
fn each_list_is_replaced_in_one_step() {
    let folder: PathBuf = fixture("certificate-lists-one-step");
    let before = TheTwoLists {
        ours: vec![b'o'; 4096],
        all_and_ours: vec![b'a'; 4096],
    };
    write_lists(&folder, &before).expect("writes");
    let old_ours: PathBuf = folder.join("ours.pem");
    let old_inode: u64 = fs::metadata(&old_ours).expect("exists").ino();
    let mut still_old = fs::File::open(&old_ours).expect("opens");
    let after = TheTwoLists {
        ours: vec![b'O'; 4096],
        all_and_ours: vec![b'A'; 4096],
    };
    write_lists(&folder, &after).expect("writes");
    let new_inode: u64 = fs::metadata(&old_ours).expect("exists").ino();
    assert_ne!(
        old_inode, new_inode,
        "the file was replaced, not overwritten"
    );
    let mut old_bytes: Vec<u8> = Vec::new();
    still_old.read_to_end(&mut old_bytes).expect("can be read");
    assert_eq!(old_bytes, before.ours);
    assert_eq!(fs::read(&old_ours).expect("reads"), after.ours);
    assert_eq!(
        fs::read(folder.join("all-and-ours.pem")).expect("reads"),
        after.all_and_ours
    );
    assert_eq!(fs::read_dir(&folder).expect("reads").count(), 2);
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

/// What:
/// A folder name for a process number no test uses.
/// Why:
/// The sweep looks at the name of every certificate folder it finds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anOldFolderNamed = (base: string, number: number) => join(base, `secret-store-certificates-4294967295-${number}`);
/// ```
fn an_old_folder_named(
    base: &Path,
    number: u32,
) -> PathBuf {
    return base.join(format!("secret-store-certificates-4294967295-{number}"));
}

/// What:
/// Sets a folder's modification time two hours back.
/// Why:
/// The sweep removes only folders older than an hour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { utimesSync } from 'node:fs';
/// ```
fn make_old(folder: &Path) {
    // What:
    // The moment two hours before now.
    // Why:
    // It is older than the hour the sweep waits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const twoHoursAgo = new Date(Date.now() - 2 * 60 * 60 * 1000);
    // ```
    let two_hours_ago: SystemTime = SystemTime::now()
        .checked_sub(Duration::from_secs(2 * 60 * 60))
        .expect("the clock is past the start of the computer");
    // What:
    // The open handle of the folder.
    // Why:
    // Its modification time is set through the handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = openSync(folder, 'r');
    // ```
    let handle: fs::File = fs::File::open(folder).expect("the folder opens");
    handle
        .set_modified(two_hours_ago)
        .expect("the folder time is set");
}

/// The next preparation removes an old folder nobody holds,
/// and keeps an old folder a door holds and a young one.
#[test]
fn an_old_folder_nobody_holds_is_removed_when_the_next_container_is_prepared() {
    let base: PathBuf = fixture("certificate-lists-old-folders");
    let lists = TheTwoLists {
        ours: b"OURS\n".to_vec(),
        all_and_ours: b"ALL\n".to_vec(),
    };
    let stale: PathBuf = an_old_folder_named(&base, 0);
    let young: PathBuf = an_old_folder_named(&base, 1);
    fs::create_dir(&stale).expect("makes a folder");
    fs::create_dir(&young).expect("makes a folder");
    make_old(&stale);
    let _chosen: PathBuf = make_folder_for_one_container(&base, &lists).expect("can be made");
    assert!(young.exists(), "a young folder stays");
    assert!(!stale.exists(), "an old folder nobody holds goes");
}

/// What:
/// The marker that tells the collision test it is the child process.
/// Why:
/// The parent starts the same test binary again for the child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FRESH = 'SECRET_STORE_TEST_FRESH_COUNTER';
/// ```
const FRESH: &str = "SECRET_STORE_TEST_FRESH_COUNTER";

/// What:
/// The whole test name to start again.
/// Why:
/// `--exact` needs the name the test harness lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theTestName = (name: string) => `${modulePathWithoutCrate()}::${name}`;
/// ```
fn the_test_name(name: &str) -> String {
    let module: &str = module_path!();
    let without_crate: &str = match module.split_once("::") {
        Some((_, rest)) => rest,
        None => module,
    };
    return format!("{without_crate}::{name}");
}

/// A new folder takes the next free name when a folder with the first name is there.
/// Two containers never share one folder,
/// even after the process number of the first came around again.
#[test]
fn the_next_free_name_is_kept_when_its_name_is_taken() {
    if std::env::var(FRESH).is_err() {
        let name: String = the_test_name("the_next_free_name_is_kept_when_its_name_is_taken");
        let output: Output =
            Command::new(std::env::current_exe().expect("the test binary has a path"))
                .args(["--exact", &name, "--nocapture"])
                .env(FRESH, "yes")
                .output()
                .expect("the test binary starts again");
        let whole: String = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            output.status.success() && whole.contains("1 passed"),
            "the collision test failed in a fresh process:\n{whole}"
        );
        return;
    }
    let base: PathBuf = fixture("certificate-lists-taken-name");
    let lists = TheTwoLists {
        ours: b"OURS\n".to_vec(),
        all_and_ours: b"ALL\n".to_vec(),
    };
    let taken: PathBuf = base.join(format!(
        "secret-store-certificates-{}-0",
        std::process::id()
    ));
    fs::create_dir(&taken).expect("makes a folder");
    write_lists(&taken, &lists).expect("writes");
    let chosen: PathBuf = make_folder_for_one_container(&base, &lists).expect("can be made");
    assert_ne!(chosen, taken, "the taken name is not used again");
    assert_eq!(
        fs::read(chosen.join("ours.pem")).expect("reads"),
        lists.ours,
        "the new folder holds its own lists"
    );
    assert_eq!(
        fs::read(taken.join("ours.pem")).expect("reads"),
        lists.ours,
        "the other container keeps its folder"
    );
}

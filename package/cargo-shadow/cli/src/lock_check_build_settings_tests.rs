//! The tests of the build-setting check:
//! the text every spelling of a chosen build folder is written in,
//! the names Cargo reads files under,
//! and the chain of folders above a workspace root.
//! The folders that must keep the caller on the existing path are asserted here,
//! and so are the folders that must not.
//! The answers a chain of real folders is asked for are weaker on a machine whose own Cargo configuration chooses a build
//! folder,
//! because that file sits above every fixture and answers the refusal by itself;
//! the cases that can only be answered one way are the ones pinned,
//! and the positive answer is asked of `/`,
//! the one root whose chain holds nothing of this account's own.

use std::{
    fs,
    io::ErrorKind,
    os::unix::fs::symlink,
    path::{
        Path,
        PathBuf,
    },
};

use crate::lock_check_build_settings::{
    CONFIG_DIRECTORY,
    CONFIG_FILE_NAMES,
    folder_leaves_the_build_folder_at_the_default,
    text_leaves_the_build_folder_at_the_default,
    uses_default_build_folders,
};
use crate::test_scratch::scratch;

/// What:
/// `fn assert_nothing_above_the_file_system_root_chooses_a_build_folder()` states the one property of the machine
/// that the cases asking about `/` rest on:
/// neither configuration name exists in `/.cargo`.
/// Why:
/// these cases need a chain in which nothing but the fixture can answer no,
/// and `/` is its own only parent;
/// a machine that keeps a configuration there is named by this control instead of failing a later assertion it did not
/// explain.
fn assert_nothing_above_the_file_system_root_chooses_a_build_folder() {
    for name in CONFIG_FILE_NAMES {
        let path: PathBuf = Path::new("/").join(CONFIG_DIRECTORY).join(name);
        match fs::symlink_metadata(&path) {
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => panic!(
                "this control could not tell whether {} exists: {error}",
                path.display()
            ),
            Ok(_) => panic!(
                "this control needs no configuration at {}, and this machine keeps one there",
                path.display()
            ),
        }
    }
}

#[test]
fn a_document_that_names_no_build_folder_leaves_the_default() {
    assert!(text_leaves_the_build_folder_at_the_default(""));
    assert!(text_leaves_the_build_folder_at_the_default(
        "[env]\nZIG_GLOBAL_CACHE_DIR = \"zig\"\nSLINT_ENABLE_EXPERIMENTAL_FEATURES = \"1\"\n"
    ));
    assert!(text_leaves_the_build_folder_at_the_default(
        "[target.x86_64-unknown-linux-gnu]\nlinker = \"clang\"\n"
    ));
    assert!(text_leaves_the_build_folder_at_the_default(
        "[alias]\nb = \"build\"\n\n[net]\noffline = true\n"
    ));
}

#[test]
fn either_directory_option_in_a_build_table_chooses_a_folder() {
    let chosen: [&str; 6] = [
        "[build]\nbuild-dir = \"{cargo-cache-home}/build/{workspace-path-hash}\"\n",
        "[build]\ntarget-dir = \"target\"\n",
        "[build]\nbuild-dir = \"{misprint}\"\n",
        "build.build-dir = \"here\"\n",
        "build.target-dir = \"here\"\n",
        "build = { target-dir = \"here\" }\n",
    ];
    for text in chosen {
        assert!(
            !text_leaves_the_build_folder_at_the_default(text),
            "this text chooses a folder: {text:?}"
        );
    }
}

#[test]
fn any_build_table_is_left_to_the_existing_path_even_without_a_directory() {
    assert!(!text_leaves_the_build_folder_at_the_default(
        "[build]\njobs = 2\n"
    ));
}

#[test]
fn an_include_key_leaves_the_answer_unknown() {
    assert!(!text_leaves_the_build_folder_at_the_default(
        "include = [\"shared.toml\"]\n"
    ));
    assert!(!text_leaves_the_build_folder_at_the_default(
        "include = [{ path = \"shared.toml\", optional = true }]\n"
    ));
    assert!(!text_leaves_the_build_folder_at_the_default(
        "include = [\"shared.toml\"]\n\n[env]\nRUST_BACKTRACE = \"1\"\n"
    ));
}

#[test]
fn text_that_is_not_a_configuration_is_unknown() {
    assert!(!text_leaves_the_build_folder_at_the_default("[build\n"));
    assert!(!text_leaves_the_build_folder_at_the_default(
        "[build]\njobs = = 2\n"
    ));
}

#[test]
fn a_folder_with_no_configuration_file_leaves_the_default() {
    let root = scratch();
    let cargo_home = scratch();

    assert!(folder_leaves_the_build_folder_at_the_default(
        &root.path().join(CONFIG_DIRECTORY)
    ));
    assert!(folder_leaves_the_build_folder_at_the_default(
        cargo_home.path()
    ));
}

#[test]
fn the_legacy_file_name_is_read_too_and_a_plain_one_is_eligible() {
    let root = scratch();
    let folder: PathBuf = root.path().join(CONFIG_DIRECTORY);
    fs::create_dir_all(&folder).expect("the .cargo folder of the fixture");

    fs::write(folder.join("config"), "[env]\nRUST_BACKTRACE = \"1\"\n").expect("the legacy file");
    assert!(folder_leaves_the_build_folder_at_the_default(&folder));

    fs::write(
        folder.join("config"),
        "[build]\ntarget-dir = \"elsewhere\"\n",
    )
    .expect("the legacy file");
    assert!(!folder_leaves_the_build_folder_at_the_default(&folder));
}

#[test]
fn a_name_that_is_not_a_readable_configuration_keeps_the_existing_path() {
    let root = scratch();
    let folder: PathBuf = root.path().join(CONFIG_DIRECTORY);
    fs::create_dir_all(&folder).expect("the .cargo folder of the fixture");

    fs::create_dir(folder.join("config.toml")).expect("a folder where the current name would be");
    assert!(!folder_leaves_the_build_folder_at_the_default(&folder));
    fs::remove_dir(folder.join("config.toml")).expect("the folder at the current name");

    symlink(folder.join("config"), folder.join("config"))
        .expect("a link that leads round to itself");
    assert!(!folder_leaves_the_build_folder_at_the_default(&folder));
    fs::remove_file(folder.join("config")).expect("the link that leads round");

    fs::write(folder.join("config.toml"), "[build\njobs = 2\n").expect("text Cargo would reject");
    assert!(!folder_leaves_the_build_folder_at_the_default(&folder));

    fs::write(folder.join("config.toml"), [0xff_u8, 0xfe, 0x00]).expect("bytes that are not text");
    assert!(!folder_leaves_the_build_folder_at_the_default(&folder));
}

#[test]
fn the_roots_own_configuration_is_read() {
    let root = scratch();
    let folder: PathBuf = root.path().join(CONFIG_DIRECTORY);
    fs::create_dir_all(&folder).expect("the .cargo folder of the root");
    fs::write(
        folder.join("config.toml"),
        "[build]\nbuild-dir = \"/var/build\"\n",
    )
    .expect("the root's configuration");
    let cargo_home = scratch();

    assert!(!uses_default_build_folders(root.path(), cargo_home.path()));
}

#[test]
fn a_folder_above_the_root_that_chooses_a_build_folder_keeps_the_existing_path() {
    let outer = scratch();
    let above: PathBuf = outer.path().join(CONFIG_DIRECTORY);
    fs::create_dir_all(&above).expect("the .cargo folder above the root");
    fs::write(
        above.join("config.toml"),
        "[build]\ntarget-dir = \"elsewhere\"\n",
    )
    .expect("the file above the root");
    let cargo_home = scratch();
    let root: PathBuf = outer.path().join("workspace/member");
    fs::create_dir_all(&root).expect("the workspace root of the fixture");

    assert!(!uses_default_build_folders(&root, cargo_home.path()));
}

#[test]
fn a_cargo_home_that_chooses_a_build_folder_keeps_the_existing_path() {
    assert_nothing_above_the_file_system_root_chooses_a_build_folder();
    let cargo_home = scratch();
    fs::write(
        cargo_home.path().join("config.toml"),
        "[build]\nbuild-dir = \"{cargo-cache-home}/build/{workspace-path-hash}\"\n",
    )
    .expect("the home configuration");

    assert!(!uses_default_build_folders(
        Path::new("/"),
        cargo_home.path()
    ));
}

#[test]
fn a_clean_cargo_home_under_no_folder_of_this_machine_leaves_the_default() {
    assert_nothing_above_the_file_system_root_chooses_a_build_folder();
    let cargo_home = scratch();

    assert!(uses_default_build_folders(
        Path::new("/"),
        cargo_home.path()
    ));
}

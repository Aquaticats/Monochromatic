//! Sidecar controls for the shared pacman mirror-retry wrapper mount helper.

use std::path::Path;

use crate::pacman_mirror_retry_wrapper_mount::{
    MOUNT_VOLUME_FLAG,
    TAG_OPTION,
    add_shared_wrapper_mount,
    mount_argument_from_answer,
    wrapper_program_arguments,
    wrapper_program_path,
};

#[test]
fn wrapper_program_path_and_arguments_name_the_shared_owner_bin() {
    let path = wrapper_program_path(Path::new("/root"));
    assert_eq!(
        path,
        std::path::PathBuf::from(
            "/root/package/test-harness/core-matrix/src/bin/pacman-mirror-retry-wrapper.ts"
        )
    );
    assert_eq!(
        wrapper_program_arguments(path.as_path(), Path::new("/root/context")),
        vec![
            String::from(
                "/root/package/test-harness/core-matrix/src/bin/pacman-mirror-retry-wrapper.ts"
            ),
            String::from("--directory"),
            String::from("/root/context"),
        ]
    );
}

#[test]
fn mount_argument_reads_the_two_owner_lines() {
    let volume = mount_argument_from_answer(
        "pacman\n/usr/local/bin/pacman\n",
        Path::new("/root/context"),
    )
    .expect("two owner lines make one volume word");
    assert_eq!(volume, "/root/context/pacman:/usr/local/bin/pacman:ro");
}

#[test]
fn mount_argument_refuses_missing_or_extra_lines() {
    let no_name = mount_argument_from_answer("", Path::new("/root/context"))
        .expect_err("no first line refuses");
    assert!(no_name.contains("printed no first line naming its wrapper file"));
    let no_destination = mount_argument_from_answer("pacman\n", Path::new("/root/context"))
        .expect_err("no second line refuses");
    assert!(no_destination.contains("printed no second line naming its mount destination"));
    let extra = mount_argument_from_answer(
        "pacman\n/usr/local/bin/pacman\nextra\n",
        Path::new("/root/context"),
    )
    .expect_err("extra line refuses");
    assert!(extra.contains("printed more than the two lines"));
}

#[test]
fn add_shared_wrapper_mount_places_volume_before_tag() {
    let mut words = vec![
        String::from("build"),
        String::from("--pull=never"),
        String::from(TAG_OPTION),
        String::from("localhost/image:tag"),
        String::from("--file"),
        String::from("/root/Containerfile"),
        String::from("/root/context"),
    ];
    add_shared_wrapper_mount(
        &mut words,
        "pacman\n/usr/local/bin/pacman\n",
        Path::new("/root/context"),
    )
    .expect("the mount is inserted");
    let tag_index = words
        .iter()
        .position(|word| return word == TAG_OPTION)
        .expect("tag remains");
    assert_eq!(words[tag_index - 2], MOUNT_VOLUME_FLAG);
    assert_eq!(
        words[tag_index - 1],
        "/root/context/pacman:/usr/local/bin/pacman:ro"
    );
    let missing_tag = add_shared_wrapper_mount(
        &mut vec![String::from("build")],
        "pacman\n/usr/local/bin/pacman\n",
        Path::new("/root/context"),
    )
    .expect_err("no tag refuses");
    assert!(missing_tag.contains("carry no --tag option"));
}

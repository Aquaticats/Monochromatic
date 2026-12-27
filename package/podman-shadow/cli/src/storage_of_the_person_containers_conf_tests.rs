//! Tests of the containers.conf files a call of podman names through `CONTAINERS_CONF` and
//! `CONTAINERS_CONF_OVERRIDE`.

/// Import the owned and borrowed path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the storage question,
/// its facts and the manager folders.
use super::{
    StorageFacts,
    judge_storage,
};
/// Import the disposable folder of one test.
use crate::lean::test_support::scratch;
/// Import the manager folders the usual manager uses.
use crate::manager_xdg_folders::ManagerXdgFolders;

/// What:
/// `fn facts_with(environment: Vec<(String, String)>) -> StorageFacts` is a call on the person's own storage
/// with the named extra variables.
/// Why:
/// Each test names only the variable it is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function factsWith(environment: [string, string][]): StorageFacts
/// ```
fn facts_with(environment: Vec<(String, String)>) -> StorageFacts {
    let mut variables: Vec<(std::ffi::OsString, std::ffi::OsString)> = vec![
        (
            std::ffi::OsString::from("HOME"),
            std::ffi::OsString::from("/home/fixture"),
        ),
        (
            std::ffi::OsString::from("XDG_RUNTIME_DIR"),
            std::ffi::OsString::from("/run/user/1000"),
        ),
    ];
    for (name, value) in environment {
        variables.push((
            std::ffi::OsString::from(name),
            std::ffi::OsString::from(value),
        ));
    }
    return StorageFacts {
        effective_uid: 1000,
        environment: variables,
        account_home: Some(PathBuf::from("/home/fixture")),
        in_initial_user_namespace: true,
    };
}

/// What:
/// `fn usual_manager() -> Option<ManagerXdgFolders>` is a manager that names no folder of its own.
/// Why:
/// The storage question is about the configuration file here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usualManager = (): ManagerXdgFolders => ({});
/// ```
fn usual_manager() -> Option<ManagerXdgFolders> {
    return Some(ManagerXdgFolders::default());
}

/// What:
/// `fn write_conf(folder: &Path, name: &str, text: &str) -> PathBuf` writes one configuration file.
/// Why:
/// Each case needs a file of its own without touching the person's folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeConf(folder: string, name: string, text: string): string { const path = join(folder, name); writeFileSync(path, text); return path; }
/// ```
fn write_conf(
    folder: &Path,
    name: &str,
    text: &str,
) -> PathBuf {
    let path: PathBuf = folder.join(name);
    std::fs::write(&path, text).expect("write a containers.conf fixture");
    return path;
}

/// What:
/// `fn path_text(path: &Path) -> String` lends a fixture path as the variable's text value.
/// Why:
/// The test's folders are UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathText = (path: string): string => path;
/// ```
fn path_text(path: &Path) -> String {
    return path.to_str().expect("a text path").to_string();
}

#[test]
fn a_containers_conf_that_sets_no_storage_or_remote_is_allowed() {
    let root: tempfile::TempDir = scratch();
    let benign: String = String::from(
        "# a terminal with stand-ins sets this file\n\
         [containers]\n\
         http_proxy = false\n\
         hooks_dir = [\"/somewhere/hooks\"]\n\
         [engine]\n\
         remote = false\n\
         active_service = \"\"\n\
         static_dir = \"\"\n\
         [storage]\n\
         transient_store = false\n\
         additionalimagestores = []\n",
    );
    for name in ["CONTAINERS_CONF", "CONTAINERS_CONF_OVERRIDE"] {
        let path: PathBuf = write_conf(root.path(), name, &benign);
        let facts: StorageFacts = facts_with(vec![(String::from(name), path_text(&path))]);
        assert!(
            judge_storage(&["run", "alpine"], &facts, usual_manager().as_ref()),
            "{name} with a file that only sets http_proxy and hooks_dir"
        );
    }
}

#[test]
fn every_containers_conf_setting_that_moves_storage_or_names_a_remote_is_no() {
    let root: tempfile::TempDir = scratch();
    let moving: [(&str, &str); 16] = [
        (
            "static_dir",
            "[engine]\nstatic_dir = \"/somewhere/static\"\n",
        ),
        ("tmp_dir", "[engine]\ntmp_dir = \"/somewhere/tmp\"\n"),
        (
            "volume_path",
            "[engine]\nvolume_path = \"/somewhere/volumes\"\n",
        ),
        (
            "image_copy_tmp_dir",
            "[engine]\nimage_copy_tmp_dir = \"/somewhere/image-tmp\"\n",
        ),
        ("remote", "[engine]\nremote = true\n"),
        ("active_service", "[engine]\nactive_service = \"box\"\n"),
        (
            "service_destinations_key",
            "[engine]\nservice_destinations = \"/somewhere/connections\"\n",
        ),
        (
            "service_destinations_table",
            "[engine.service_destinations.box]\nuri = \"ssh://example\"\n",
        ),
        (
            "remote_identity",
            "[engine]\nremote_identity = \"/somewhere/key\"\n",
        ),
        ("storage_driver", "[storage]\ndriver = \"vfs\"\n"),
        ("graphroot", "[storage]\ngraphroot = \"/somewhere/graph\"\n"),
        (
            "rootless_storage_path",
            "[storage]\nrootless_storage_path = \"/somewhere/graph\"\n",
        ),
        (
            "imagestore",
            "[storage]\nimagestore = \"/somewhere/images\"\n",
        ),
        ("runroot", "[storage]\nrunroot = \"/somewhere/run\"\n"),
        ("transient_store", "[storage]\ntransient_store = true\n"),
        (
            "additional_image_stores",
            "[storage.options]\nadditionalimagestores = [\"/somewhere/images\"]\n",
        ),
    ];
    for (label, text) in moving {
        let file_name: String = format!("{label}.conf");
        let path: PathBuf = write_conf(root.path(), &file_name, text);
        for name in ["CONTAINERS_CONF", "CONTAINERS_CONF_OVERRIDE"] {
            let facts: StorageFacts = facts_with(vec![(String::from(name), path_text(&path))]);
            assert!(
                !judge_storage(&["run", "alpine"], &facts, usual_manager().as_ref()),
                "{label} in {name}"
            );
        }
    }
}

#[test]
fn a_containers_conf_that_cannot_be_read_or_is_too_large_is_no() {
    let root: tempfile::TempDir = scratch();
    let missing: PathBuf = root.path().join("missing.conf");
    let missing_facts: StorageFacts = facts_with(vec![(
        String::from("CONTAINERS_CONF_OVERRIDE"),
        path_text(&missing),
    )]);
    assert!(
        !judge_storage(&["run", "alpine"], &missing_facts, usual_manager().as_ref()),
        "a missing file"
    );
    let folder: PathBuf = root.path().join("a-folder");
    std::fs::create_dir_all(&folder).expect("folder");
    let folder_facts: StorageFacts =
        facts_with(vec![(String::from("CONTAINERS_CONF"), path_text(&folder))]);
    assert!(
        !judge_storage(&["run", "alpine"], &folder_facts, usual_manager().as_ref()),
        "a folder instead of a file"
    );
    let large_path: PathBuf = root.path().join("large.conf");
    let mut large: String = String::from("[containers]\n#");
    while large.len() <= 65_536 {
        large.push('x');
    }
    large.push('\n');
    std::fs::write(&large_path, large).expect("write the large file");
    let large_facts: StorageFacts = facts_with(vec![(
        String::from("CONTAINERS_CONF_OVERRIDE"),
        path_text(&large_path),
    )]);
    assert!(
        !judge_storage(&["run", "alpine"], &large_facts, usual_manager().as_ref()),
        "a file over the small size bound"
    );
    let invalid_path: PathBuf = root.path().join("invalid.conf");
    std::fs::write(&invalid_path, [0xff_u8, 0xfe_u8, b'\n']).expect("write invalid UTF-8");
    let invalid_facts: StorageFacts = facts_with(vec![(
        String::from("CONTAINERS_CONF"),
        path_text(&invalid_path),
    )]);
    assert!(
        !judge_storage(&["run", "alpine"], &invalid_facts, usual_manager().as_ref()),
        "a file that is not UTF-8"
    );
}

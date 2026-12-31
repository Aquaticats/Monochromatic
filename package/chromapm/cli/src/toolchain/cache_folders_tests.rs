//! What:
//! The controls of the folder rules:
//! a table over environments and platforms for each manager,
//! the wrapper's own uv and Cargo cases as cases,
//! and paths that hold a space,
//! a line break and a byte that is no UTF-8.
//! Why:
//! The wrapper and the doctor act on these answers,
//! so a rule that drifts names the wrong folder in both.

/// Imports the folder rule and its types.
use super::{
    CacheFolder,
    Platform,
    cache_folders,
    render_cache_folders,
};
/// Imports the owned operating-system text type.
use std::ffi::OsString;
/// Imports the trait that builds operating-system text from arbitrary bytes.
use std::os::unix::ffi::OsStringExt;
/// Imports the owned path type.
use std::path::PathBuf;

/// One environment built from literal pairs.
fn from_pairs(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> + use<> {
    let owned: Vec<(String, OsString)> = pairs
        .iter()
        .map(|(name, value)| return ((*name).to_string(), OsString::from(value)))
        .collect();
    return move |name: &str| -> Option<OsString> {
        for (key, value) in &owned {
            if key == name {
                return Some(value.clone());
            }
        }
        return None;
    };
}

/// One environment that also keeps bytes that are no UTF-8.
fn from_os_pairs(pairs: &[(&str, OsString)]) -> impl Fn(&str) -> Option<OsString> + use<> {
    let owned: Vec<(String, OsString)> = pairs
        .iter()
        .map(|(name, value)| return ((*name).to_string(), value.clone()))
        .collect();
    return move |name: &str| -> Option<OsString> {
        for (key, value) in &owned {
            if key == name {
                return Some(value.clone());
            }
        }
        return None;
    };
}

/// uv follows uv's own order on both platforms.
#[test]
fn uv_cache_follows_uv_on_every_platform() {
    let fixture: tempfile::TempDir = crate::test_scratch::scratch();
    let folder: PathBuf = fixture.path().join("work");
    let home: PathBuf = fixture.path().join("home");
    std::fs::create_dir_all(home.as_path()).expect("home");
    let home_text: String = home.to_string_lossy().into_owned();
    for (platform, pairs, expected_path) in [
        (
            Platform::Unix,
            vec![("UV_CACHE_DIR", "/explicit"), ("XDG_CACHE_HOME", "/xdg")],
            "/explicit",
        ),
        (
            Platform::Unix,
            vec![("UV_CACHE_DIR", ""), ("XDG_CACHE_HOME", "/xdg")],
            "/xdg/uv",
        ),
        (Platform::Unix, vec![("XDG_CACHE_HOME", "/xdg")], "/xdg/uv"),
        (Platform::Unix, vec![], ""),
        (Platform::Unix, vec![("XDG_CACHE_HOME", "cache")], ""),
        (
            Platform::MacOs,
            vec![("UV_CACHE_DIR", "/explicit")],
            "/explicit",
        ),
        (Platform::MacOs, vec![("XDG_CACHE_HOME", "/xdg")], "/xdg/uv"),
        (Platform::MacOs, vec![], ""),
    ] {
        let mut with_home: Vec<(&str, String)> = pairs
            .iter()
            .map(|(key, value)| return (*key, (*value).to_string()))
            .collect();
        with_home.push(("HOME", home_text.clone()));
        let variable = from_owned_pairs(with_home.as_slice());
        let folders: Vec<CacheFolder> = cache_folders(&variable, platform, Some(folder.as_path()));
        let expected: PathBuf = if expected_path.is_empty() {
            home.join(".cache").join("uv")
        } else {
            PathBuf::from(expected_path)
        };
        assert_eq!(
            folders
                .iter()
                .find(|entry| return entry.owner == "uv")
                .map(|entry| return entry.path.clone()),
            Some(expected),
            "{platform:?} {pairs:?}"
        );
    }
    /* The macOS legacy folder is kept only where it already exists. */
    let library: PathBuf = home.join("Library").join("Caches").join("uv");
    std::fs::create_dir_all(library.as_path()).expect("library cache");
    let variable = from_pairs(&[("HOME", home_text.as_str()), ("XDG_CACHE_HOME", "/xdg")]);
    let folders: Vec<CacheFolder> =
        cache_folders(&variable, Platform::MacOs, Some(folder.as_path()));
    assert_eq!(
        folders
            .iter()
            .find(|entry| return entry.owner == "uv")
            .map(|entry| return entry.path.clone()),
        Some(library)
    );
    let unix_folders: Vec<CacheFolder> =
        cache_folders(&variable, Platform::Unix, Some(folder.as_path()));
    assert_eq!(
        unix_folders
            .iter()
            .find(|entry| return entry.owner == "uv")
            .map(|entry| return entry.path.clone()),
        Some(PathBuf::from("/xdg/uv"))
    );
}

/// An environment built from pairs whose values are owned text.
fn from_owned_pairs<'a>(pairs: &'a [(&'a str, String)]) -> impl Fn(&str) -> Option<OsString> + 'a {
    return move |name: &str| -> Option<OsString> {
        for (key, value) in pairs {
            if *key == name {
                return Some(OsString::from(value));
            }
        }
        return None;
    };
}

/// Cargo's answers beside today's wrapper rules written as cases.
#[test]
fn cargo_answers_match_the_wrapper_cases_and_cargo_rules() {
    let fixture: tempfile::TempDir = crate::test_scratch::scratch();
    let folder: PathBuf = fixture.path().join("work");
    let home: PathBuf = fixture.path().join("home");
    std::fs::create_dir_all(home.as_path()).expect("home");
    let home_text: String = home.to_string_lossy().into_owned();
    /* Cases from the wrapper's effective_target_tests.rs, with the two
     * documented differences: CARGO_BUILD_DIR is not a Cargo variable, and
     * CARGO_BUILD_TARGET_DIR is Cargo's setting of build.target-dir. */
    let cases: Vec<(Vec<(&str, &str)>, Option<(&str, &str)>)> = vec![
        (vec![], None),
        (
            vec![("OUT_DIR", "/build/out")],
            Some(("build-script-output", "/build/out")),
        ),
        (
            vec![("CARGO_BUILD_DIR", ""), ("CARGO_TARGET_DIR", "/target")],
            Some(("build", "/target")),
        ),
        (
            vec![
                ("CARGO_TARGET_DIR", "/target"),
                ("CARGO_BUILD_BUILD_DIR", "/cargo-build"),
                ("CARGO_BUILD_DIR", "/owner-build"),
            ],
            Some(("build", "/cargo-build")),
        ),
        (
            vec![
                ("CARGO_TARGET_DIR", "/target"),
                ("CARGO_BUILD_BUILD_DIR", "/cargo-build"),
            ],
            Some(("build", "/cargo-build")),
        ),
        (
            vec![
                ("CARGO_TARGET_DIR", "/target"),
                ("CARGO_BUILD_TARGET_DIR", "/build-target"),
            ],
            Some(("build", "/target")),
        ),
        (
            vec![("CARGO_BUILD_TARGET_DIR", "/build-target")],
            Some(("build", "/build-target")),
        ),
        (vec![("CARGO_BUILD_DIR", "/owner-build")], None),
    ];
    for (pairs, expected) in cases {
        let mut with_home: Vec<(&str, &str)> = pairs.clone();
        with_home.push(("HOME", home_text.as_str()));
        let variable = from_pairs(with_home.as_slice());
        let folders: Vec<CacheFolder> =
            cache_folders(&variable, Platform::Unix, Some(folder.as_path()));
        let found: Vec<(&str, PathBuf)> = folders
            .iter()
            .filter(|entry| {
                return entry.owner == "cargo"
                    && (entry.kind == "build" || entry.kind == "build-script-output");
            })
            .map(|entry| return (entry.kind, entry.path.clone()))
            .collect();
        let wanted: Vec<(&str, PathBuf)> = match expected {
            Some((kind, path)) => vec![(kind, PathBuf::from(path))],
            None => Vec::new(),
        };
        assert_eq!(found, wanted, "{pairs:?}");
    }
    /* Relative values are resolved against the folder, as Cargo resolves
     * them against its working directory (`doc/book/src/reference/config.md`,
     * `build.target-dir`). */
    let target_variable =
        from_pairs(&[("HOME", home_text.as_str()), ("CARGO_TARGET_DIR", "target")]);
    let target_folders: Vec<CacheFolder> =
        cache_folders(&target_variable, Platform::Unix, Some(folder.as_path()));
    assert_eq!(
        target_folders
            .iter()
            .find(|entry| return entry.owner == "cargo" && entry.kind == "build")
            .map(|entry| return entry.path.clone()),
        Some(folder.join("target"))
    );
    /* Cargo's registry cache sits under CARGO_HOME, whose default is HOME/.cargo. */
    let cargo_home_variable = from_pairs(&[("HOME", home_text.as_str()), ("CARGO_HOME", "/cargo")]);
    let cargo_home_folders: Vec<CacheFolder> =
        cache_folders(&cargo_home_variable, Platform::Unix, Some(folder.as_path()));
    assert_eq!(
        cargo_home_folders
            .iter()
            .find(|entry| return entry.owner == "cargo" && entry.kind == "registry")
            .map(|entry| return entry.path.clone()),
        Some(PathBuf::from("/cargo/registry"))
    );
    let default_variable = from_pairs(&[("HOME", home_text.as_str())]);
    let default_folders: Vec<CacheFolder> =
        cache_folders(&default_variable, Platform::Unix, Some(folder.as_path()));
    assert_eq!(
        default_folders
            .iter()
            .find(|entry| return entry.owner == "cargo" && entry.kind == "registry")
            .map(|entry| return entry.path.clone()),
        Some(home.join(".cargo").join("registry"))
    );
}

/// pnpm's store follows pnpm's settings and platform defaults.
#[test]
fn pnpm_store_follows_pnpm_on_every_platform() {
    let fixture: tempfile::TempDir = crate::test_scratch::scratch();
    let folder: PathBuf = fixture.path().join("work");
    let home: PathBuf = fixture.path().join("home");
    std::fs::create_dir_all(home.as_path()).expect("home");
    std::fs::write(fixture.path().join("pnpm-workspace.yaml"), "")
        .expect("isolate the fixture from a workspace above it");
    let home_text: String = home.to_string_lossy().into_owned();
    /* These folders stand beside the project,
     * because pnpm moves a default store that is on another file system than the project. */
    let pnpm_home: PathBuf = fixture.path().join("pnpm");
    let pnpm_home_text: String = pnpm_home.to_string_lossy().into_owned();
    let data_home: PathBuf = fixture.path().join("xdg");
    let data_home_text: String = data_home.to_string_lossy().into_owned();
    for (platform, pairs, expected) in [
        (
            Platform::Unix,
            vec![("HOME", home_text.as_str())],
            home.join(".local").join("share").join("pnpm").join("store"),
        ),
        (
            Platform::MacOs,
            vec![("HOME", home_text.as_str())],
            home.join("Library").join("pnpm").join("store"),
        ),
        (
            Platform::Unix,
            vec![
                ("HOME", home_text.as_str()),
                ("PNPM_HOME", pnpm_home_text.as_str()),
            ],
            pnpm_home.join("store"),
        ),
        (
            Platform::Unix,
            vec![
                ("HOME", home_text.as_str()),
                ("PNPM_HOME", pnpm_home_text.as_str()),
                ("XDG_DATA_HOME", data_home_text.as_str()),
            ],
            pnpm_home.join("store"),
        ),
        (
            Platform::Unix,
            vec![
                ("HOME", home_text.as_str()),
                ("XDG_DATA_HOME", data_home_text.as_str()),
            ],
            data_home.join("pnpm").join("store"),
        ),
        (
            Platform::MacOs,
            vec![
                ("HOME", home_text.as_str()),
                ("PNPM_CONFIG_STORE_DIR", "/configured"),
            ],
            PathBuf::from("/configured"),
        ),
        (
            Platform::Unix,
            vec![
                ("HOME", home_text.as_str()),
                ("pnpm_config_store_dir", "/configured"),
            ],
            PathBuf::from("/configured"),
        ),
    ] {
        let variable = from_pairs(pairs.as_slice());
        let folders: Vec<CacheFolder> = cache_folders(&variable, platform, Some(folder.as_path()));
        assert_eq!(
            folders
                .iter()
                .find(|entry| return entry.owner == "pnpm")
                .map(|entry| return entry.path.clone()),
            Some(expected),
            "{platform:?} {pairs:?}"
        );
    }
    /* The workspace file names the store, relative to its own folder, and
     * ${HOME} is expanded. */
    let workspace: PathBuf = fixture.path().join("workspace");
    let nested: PathBuf = workspace.join("package");
    std::fs::create_dir_all(nested.as_path()).expect("workspace");
    std::fs::write(
        workspace.join("pnpm-workspace.yaml"),
        "packages: []\nstoreDir: ${HOME}/ws-store # comment\n",
    )
    .expect("write workspace");
    let workspace_variable = from_pairs(&[("HOME", home_text.as_str())]);
    let workspace_folders: Vec<CacheFolder> =
        cache_folders(&workspace_variable, Platform::Unix, Some(nested.as_path()));
    assert_eq!(
        workspace_folders
            .iter()
            .find(|entry| return entry.owner == "pnpm")
            .map(|entry| return entry.path.clone()),
        Some(home.join("ws-store"))
    );
    std::fs::write(
        workspace.join("pnpm-workspace.yaml"),
        "packages: []\nstoreDir: relative-store\n",
    )
    .expect("rewrite workspace");
    let relative_folders: Vec<CacheFolder> =
        cache_folders(&workspace_variable, Platform::Unix, Some(nested.as_path()));
    assert_eq!(
        relative_folders
            .iter()
            .find(|entry| return entry.owner == "pnpm")
            .map(|entry| return entry.path.clone()),
        Some(workspace.join("relative-store"))
    );
    /* The global config file names the store too, and the environment beats
     * both. */
    let config_home: PathBuf = fixture.path().join("config");
    let pnpm_config: PathBuf = config_home.join("pnpm");
    std::fs::create_dir_all(pnpm_config.as_path()).expect("config");
    std::fs::write(
        pnpm_config.join("config.yaml"),
        "storeDir: /global-config-store\n",
    )
    .expect("write config");
    let config_home_text: String = config_home.to_string_lossy().into_owned();
    let global_variable = from_pairs(&[
        ("HOME", home_text.as_str()),
        ("XDG_CONFIG_HOME", config_home_text.as_str()),
    ]);
    let outside: PathBuf = fixture.path().join("outside");
    std::fs::create_dir_all(outside.as_path()).expect("outside");
    let global_folders: Vec<CacheFolder> =
        cache_folders(&global_variable, Platform::Unix, Some(outside.as_path()));
    assert_eq!(
        global_folders
            .iter()
            .find(|entry| return entry.owner == "pnpm")
            .map(|entry| return entry.path.clone()),
        Some(PathBuf::from("/global-config-store"))
    );
    let environment_variable = from_pairs(&[
        ("HOME", home_text.as_str()),
        ("XDG_CONFIG_HOME", config_home_text.as_str()),
        ("PNPM_CONFIG_STORE_DIR", "/env-store"),
    ]);
    let environment_folders: Vec<CacheFolder> = cache_folders(
        &environment_variable,
        Platform::Unix,
        Some(outside.as_path()),
    );
    assert_eq!(
        environment_folders
            .iter()
            .find(|entry| return entry.owner == "pnpm")
            .map(|entry| return entry.path.clone()),
        Some(PathBuf::from("/env-store"))
    );
}

/// pnpm reads its global configuration file from the macOS preferences folder.
#[test]
fn pnpm_reads_the_macos_global_config_file() {
    let fixture: tempfile::TempDir = crate::test_scratch::scratch();
    let folder: PathBuf = fixture.path().join("work");
    let home: PathBuf = fixture.path().join("home");
    std::fs::create_dir_all(folder.as_path()).expect("work");
    std::fs::write(fixture.path().join("pnpm-workspace.yaml"), "")
        .expect("isolate the fixture from a workspace above it");
    let preferences: PathBuf = home.join("Library").join("Preferences").join("pnpm");
    std::fs::create_dir_all(preferences.as_path()).expect("macos config folder");
    std::fs::write(
        preferences.join("config.yaml"),
        "storeDir: /macos-config-store\n",
    )
    .expect("write macos config");
    let home_text: String = home.to_string_lossy().into_owned();
    let variable = from_pairs(&[("HOME", home_text.as_str())]);
    let folders: Vec<CacheFolder> =
        cache_folders(&variable, Platform::MacOs, Some(folder.as_path()));
    assert_eq!(
        folders
            .iter()
            .find(|entry| return entry.owner == "pnpm")
            .map(|entry| return entry.path.clone()),
        Some(PathBuf::from("/macos-config-store"))
    );
}

/// pnpm puts the default store on the project's own file system.
#[test]
fn pnpm_store_moves_to_the_projects_own_volume() {
    use std::os::unix::fs::MetadataExt;

    let fixture: tempfile::TempDir = crate::test_scratch::scratch();
    let home: PathBuf = fixture.path().join("home");
    std::fs::create_dir_all(home.as_path()).expect("home");
    std::fs::write(fixture.path().join("pnpm-workspace.yaml"), "")
        .expect("isolate the fixture from a workspace above it");
    let shared: &std::path::Path = std::path::Path::new("/dev/shm");
    let shared_device: u64 = std::fs::metadata(shared)
        .expect("/dev/shm exists for this control")
        .dev();
    let fixture_device: u64 = std::fs::metadata(fixture.path())
        .expect("fixture metadata")
        .dev();
    assert_ne!(
        shared_device, fixture_device,
        "/dev/shm must be a file system of its own for this control"
    );
    assert_ne!(
        std::fs::metadata("/").expect("root").dev(),
        shared_device,
        "/dev/shm must not share the root file system for this control"
    );
    let project_root: tempfile::TempDir =
        tempfile::tempdir_in(shared).expect("/dev/shm scratch folder");
    let project: PathBuf = project_root.path().join("work");
    std::fs::create_dir_all(project.as_path()).expect("project");
    assert_eq!(
        std::fs::metadata(project.as_path())
            .expect("project metadata")
            .dev(),
        shared_device
    );
    let home_text: String = home.to_string_lossy().into_owned();
    let variable = from_pairs(&[("HOME", home_text.as_str())]);
    let folders: Vec<CacheFolder> =
        cache_folders(&variable, Platform::Unix, Some(project.as_path()));
    assert_eq!(
        folders
            .iter()
            .find(|entry| return entry.owner == "pnpm")
            .map(|entry| return entry.path.clone()),
        Some(shared.join(".pnpm-store"))
    );
}

/// A project on its own mount point keeps the default store beside node_modules.
#[test]
fn a_project_that_is_its_own_mount_point_keeps_its_store_beside_it() {
    let home_default: PathBuf = PathBuf::from("/home/.local/share/pnpm/store");
    let pkg_root: &std::path::Path = std::path::Path::new("/mnt/project");
    let store: PathBuf = super::pnpm::store_for_devices(
        home_default,
        pkg_root,
        2,
        Some(1),
        &[
            (PathBuf::from("/"), 1),
            (PathBuf::from("/mnt"), 1),
            (PathBuf::from("/mnt/project"), 2),
        ],
    );
    assert_eq!(
        store,
        PathBuf::from("/mnt/project/node_modules/.pnpm-store")
    );
}

/// A path holding a space,
/// a line break and a byte that is no UTF-8 stays one line.
#[test]
fn a_path_keeps_its_space_line_break_and_non_text_bytes() {
    let fixture: tempfile::TempDir = crate::test_scratch::scratch();
    let raw: OsString = OsString::from_vec(b"/cache with space\nand\xffbyte".to_vec());
    let variable = from_os_pairs(&[("UV_CACHE_DIR", raw.clone())]);
    let folders: Vec<CacheFolder> = cache_folders(&variable, Platform::Unix, Some(fixture.path()));
    assert_eq!(folders.len(), 1);
    assert_eq!(folders[0].path, PathBuf::from(raw));
    let text: String = render_cache_folders(folders.as_slice());
    assert_eq!(text, "uv\tcache\t/cache%20with%20space%0Aand%FFbyte\n");
}

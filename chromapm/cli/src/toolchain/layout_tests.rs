//! Unit tests of the scopes,
//! the install layout and the binary search,
//! all against injected environments and disposable directories.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use super::cargo_installs::{
    CARGO_NAMESPACE,
    CURRENT_LINK_NAME,
};
use super::fixtures::sample_lock;
use super::layout::{
    applies_to_family,
    bin_search_dirs,
    find_bin_under,
    find_tool_bin,
    install_dir_name,
    is_executable,
    manager_native_bin_dirs,
    physical_pnpm_home,
    platform_id,
    tool_directory,
    tool_install_dir,
    uv_tool_bin_dir,
};
use super::model::{
    LockedTool,
    OsFamily,
};
use super::scope::{
    EXPOSURE_DIR_RELATIVE,
    EnvMap,
    LOCK_FILE_NAME,
    PLAN_FILE_NAME,
    ScopeKind,
    find_repo_root,
    global_scope,
    home_dir,
    repo_scope,
    resolve_scope,
};
use crate::test_scratch::scratch;

fn sample_tool(id: &str) -> LockedTool {
    let lock = sample_lock();
    return lock
        .tool(id)
        .expect("the sample lock holds the tool")
        .clone();
}

fn write_executable(path: &Path) {
    fs::create_dir_all(path.parent().expect("a parent")).expect("make the directory");
    fs::write(path, "#!/bin/sh\n").expect("write the file");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("chmod");
    }
}

#[test]
fn platform_ids_name_os_cpu_and_musl() {
    assert_eq!(platform_id("linux", "x86_64", false), "linux-x64");
    assert_eq!(platform_id("linux", "aarch64", false), "linux-arm64");
    assert_eq!(platform_id("linux", "x86_64", true), "linux-x64-musl");
    assert_eq!(platform_id("linux", "aarch64", true), "linux-arm64-musl");
    assert_eq!(platform_id("macos", "aarch64", false), "macos-arm64");
    assert_eq!(platform_id("macos", "aarch64", true), "macos-arm64");
    assert_eq!(platform_id("windows", "x86_64", false), "windows-x64");
    assert_eq!(platform_id("freebsd", "riscv64", false), "freebsd-riscv64");
}

#[test]
fn install_directory_names_collapse_runs_of_unusual_characters() {
    assert_eq!(install_dir_name("node"), "node");
    assert_eq!(install_dir_name("cargo:fd-find"), "cargo-fd-find");
    assert_eq!(
        install_dir_name("npm:@actions/languageserver"),
        "npm-actions-languageserver"
    );
    assert_eq!(install_dir_name("llama.cpp"), "llama.cpp");
}

#[test]
fn a_tool_version_installs_below_its_own_directory() {
    let root = Path::new("/data/toolchain");
    assert_eq!(
        tool_install_dir(root, "node", "26.13.0").expect("plain names"),
        PathBuf::from("/data/toolchain/node/26.13.0")
    );
    assert_eq!(
        tool_directory(root, "node").expect("a plain name"),
        PathBuf::from("/data/toolchain/node")
    );
}

#[test]
fn the_os_filter_admits_the_listed_families_only() {
    assert!(applies_to_family(&None, Some(OsFamily::Windows)));
    assert!(applies_to_family(
        &Some(vec![OsFamily::Linux]),
        Some(OsFamily::Linux)
    ));
    assert!(!applies_to_family(
        &Some(vec![OsFamily::Linux]),
        Some(OsFamily::Macos)
    ));
    assert!(!applies_to_family(&Some(vec![OsFamily::Linux]), None));
}

#[test]
fn the_repository_scope_puts_plan_lock_and_payloads_where_the_ide_and_ci_expect() {
    let root = scratch();
    let home = root.path().join("home");
    let home_text = home.to_str().expect("the fixture home is UTF-8");
    let env = EnvMap::from_pairs(&[("HOME", home_text)]);
    let scope = repo_scope(Path::new("/work/tree"), &env).expect("a scope");
    assert_eq!(scope.kind, ScopeKind::Repo);
    assert_eq!(
        scope.plan_file,
        Path::new("/work/tree").join(PLAN_FILE_NAME)
    );
    assert_eq!(
        scope.lock_file,
        Path::new("/work/tree").join(LOCK_FILE_NAME)
    );
    assert_eq!(
        scope.exposure_dir,
        Path::new("/work/tree").join(EXPOSURE_DIR_RELATIVE)
    );
    assert_eq!(scope.exposure_dir_relative, EXPOSURE_DIR_RELATIVE);
    assert_eq!(
        scope.link_dir,
        PathBuf::from("/work/tree/.cache/monochromatic-git-policy-cli-bin")
    );
    assert_eq!(
        scope.toolchain_root,
        home.join(".local/share/monochromatic-dev/toolchain")
    );
    assert_eq!(
        scope.toolchain_bin_dir,
        home.join(".local/share/monochromatic-dev/toolchain/bin")
    );
}

#[test]
fn xdg_variables_move_the_data_and_config_directories() {
    let env = EnvMap::from_pairs(&[
        ("HOME", "/h"),
        ("XDG_DATA_HOME", "/data"),
        ("XDG_CONFIG_HOME", "/config"),
    ]);
    let repo = repo_scope(Path::new("/w"), &env).expect("a scope");
    assert_eq!(
        repo.toolchain_root,
        PathBuf::from("/data/monochromatic-dev/toolchain")
    );
    let global = global_scope(&env).expect("a scope");
    assert_eq!(global.kind, ScopeKind::Global);
    assert_eq!(
        global.root,
        PathBuf::from("/config/monochromatic-dev/toolchain")
    );
    assert_eq!(
        global.plan_file,
        Path::new("/config/monochromatic-dev/toolchain").join(PLAN_FILE_NAME)
    );
    assert_eq!(
        global.toolchain_root,
        PathBuf::from("/data/monochromatic-dev/toolchain-global")
    );
    assert_eq!(
        global.exposure_dir,
        PathBuf::from("/data/monochromatic-dev/toolchain-global/exposure")
    );
    assert_eq!(global.exposure_dir_relative, "exposure");
    assert_eq!(global.link_dir, PathBuf::from("/h/.local/bin"));
}

#[test]
fn an_empty_variable_counts_as_unset() {
    let env = EnvMap::from_pairs(&[("HOME", "/h"), ("XDG_DATA_HOME", "")]);
    let scope = repo_scope(Path::new("/w"), &env).expect("a scope");
    assert_eq!(
        scope.toolchain_root,
        PathBuf::from("/h/.local/share/monochromatic-dev/toolchain")
    );
}

#[test]
fn a_missing_home_is_a_configuration_error_naming_both_variables() {
    let error = home_dir(&EnvMap::default()).expect_err("no home");
    assert!(error.text().contains("HOME"), "{error}");
    assert!(error.text().contains("USERPROFILE"), "{error}");
}

#[test]
fn the_repository_root_is_found_from_a_subdirectory_or_the_override() {
    let directory = scratch();
    let root = directory.path().join("tree");
    let nested = root.join("package").join("deep");
    fs::create_dir_all(&nested).expect("make directories");
    fs::write(root.join(PLAN_FILE_NAME), "{}").expect("write the plan");
    let env = EnvMap::from_pairs(&[("HOME", "/h")]);
    assert_eq!(find_repo_root(&nested, &env).expect("found"), root);
    let overridden = env.with("MONOCHROMATIC_WORKTREE_ROOT", "/elsewhere");
    assert_eq!(
        find_repo_root(&nested, &overridden).expect("overridden"),
        PathBuf::from("/elsewhere")
    );
    // The scratch folder lies in the build folder, and a checkout that holds its build folder has a plan above it.
    // Only the root of the file system stands above this path.
    let lonely = Path::new("/no-plan-stands-above-this-folder");
    let error = find_repo_root(lonely, &env).expect_err("no plan anywhere above");
    assert!(error.text().contains(PLAN_FILE_NAME), "{error}");
}

#[test]
fn resolve_scope_picks_global_or_repository() {
    let directory = scratch();
    let env = EnvMap::from_pairs(&[("HOME", "/h")]);
    assert_eq!(
        resolve_scope(true, directory.path(), &env)
            .expect("global")
            .kind,
        ScopeKind::Global
    );
    let rooted = env.with(
        "MONOCHROMATIC_WORKTREE_ROOT",
        directory.path().to_str().expect("utf-8"),
    );
    assert_eq!(
        resolve_scope(false, directory.path(), &rooted)
            .expect("repo")
            .kind,
        ScopeKind::Repo
    );
}

/// uv accepts a relative tool override and ignores relative XDG directories.
/// An empty setting leaves the next directory in the search available.
#[test]
fn uv_tool_directory_follows_the_precedence_of_uv_tool_dir_bin() {
    let fixture = scratch();
    let home = fixture.path().join("home");
    let bin = fixture.path().join("scripts");
    let data = fixture.path().join("data");
    let xdg = EnvMap::from_pairs(&[
        ("XDG_DATA_HOME", data.to_str().expect("data directory")),
        ("XDG_BIN_HOME", bin.to_str().expect("scripts directory")),
    ]);
    let relative = "relative-uv-bin";
    assert_eq!(
        uv_tool_bin_dir(&xdg.with("UV_TOOL_BIN_DIR", relative), &home),
        Path::new(relative)
    );
    assert_eq!(
        uv_tool_bin_dir(&xdg.with("UV_TOOL_BIN_DIR", ""), &home),
        bin
    );
    let ignored = xdg.with("XDG_BIN_HOME", "relative-xdg-bin");
    assert_eq!(uv_tool_bin_dir(&ignored, &home), data.join("../bin"));
    assert_eq!(
        uv_tool_bin_dir(&ignored.with("XDG_DATA_HOME", "relative-data"), &home),
        home.join(".local/bin")
    );
}

/// A data directory that is itself a link decides where uv's parent component leads.
/// A same-named program beside the link must never win that lookup.
#[cfg(unix)]
#[test]
fn uv_tool_directory_keeps_the_parent_step_through_a_linked_data_home() {
    let fixture = scratch();
    let home = fixture.path().join("home");
    let moved = fixture.path().join("moved");
    let data = fixture.path().join("data");
    let backing = moved.join("data");
    fs::create_dir_all(&backing).expect("the data directory behind the link");
    std::os::unix::fs::symlink(&backing, &data).expect("the linked data home");
    let env = EnvMap::from_pairs(&[
        ("HOME", home.to_str().expect("home")),
        ("XDG_DATA_HOME", data.to_str().expect("data directory")),
    ]);
    let scope = repo_scope(fixture.path(), &env).expect("a scope");
    let tool = sample_tool("pipx:slopo");
    let name = "slopo";
    let installed = moved.join("bin").join(name);
    write_executable(&installed);
    write_executable(&fixture.path().join("bin").join(name));
    let found = find_tool_bin(&tool, name, &scope, &env, &[], None).expect("the uv program");
    assert_eq!(
        fs::canonicalize(found).expect("the program found"),
        fs::canonicalize(installed).expect("the installed program")
    );
    assert!(manager_native_bin_dirs(&scope, &env).contains(&data.join("../bin")));
}

#[test]
fn manager_directories_follow_the_environment() {
    let env = EnvMap::from_pairs(&[
        ("HOME", "/h"),
        ("CARGO_HOME", "/cargo"),
        ("UV_TOOL_BIN_DIR", "/uv"),
        ("PNPM_HOME", "/pnpm"),
        ("npm_config_prefix", "/npm"),
    ]);
    let scope = repo_scope(Path::new("/w"), &env).expect("a scope");
    let dirs = manager_native_bin_dirs(&scope, &env);
    assert_eq!(dirs[0], scope.exposure_dir);
    assert_eq!(dirs[1], scope.toolchain_bin_dir);
    assert_eq!(dirs[2], PathBuf::from("/cargo/bin"));
    assert_eq!(dirs[3], PathBuf::from("/uv"));
    assert_eq!(dirs[4], PathBuf::from("/pnpm/bin"));
    assert_eq!(dirs[5], PathBuf::from("/npm/bin"));
}

#[cfg(unix)]
#[test]
fn the_physical_pnpm_home_resolves_the_longest_existing_ancestor_and_keeps_the_rest() {
    let directory = scratch();
    let physical = directory.path().join("physical");
    fs::create_dir_all(physical.join("share")).expect("make the physical directories");
    let link = directory.path().join("link");
    std::os::unix::fs::symlink(&physical, &link).expect("link");
    let canonical = fs::canonicalize(&physical).expect("exists");

    let existing = EnvMap::from_pairs(&[
        ("HOME", "/h"),
        ("PNPM_HOME", link.join("share").to_str().expect("utf-8")),
    ]);
    assert_eq!(
        physical_pnpm_home(&existing, Path::new("/h")),
        canonical.join("share"),
        "an existing home resolves through the link"
    );

    let missing = EnvMap::from_pairs(&[
        ("HOME", "/h"),
        (
            "PNPM_HOME",
            link.join("share")
                .join("pnpm")
                .join("deeper")
                .to_str()
                .expect("utf-8"),
        ),
    ]);
    assert_eq!(
        physical_pnpm_home(&missing, Path::new("/h")),
        canonical.join("share").join("pnpm").join("deeper"),
        "the part that does not exist yet follows the resolved ancestor in its original order"
    );

    let default_home = EnvMap::from_pairs(&[]);
    assert_eq!(
        physical_pnpm_home(&default_home, &link),
        canonical.join(".local").join("share").join("pnpm"),
        "without PNPM_HOME the default under the home is resolved the same way"
    );
}

#[test]
fn a_pnpm_home_with_no_existing_ancestor_keeps_its_spelling() {
    let env = EnvMap::from_pairs(&[
        ("HOME", "/h"),
        ("PNPM_HOME", "no-such-relative-directory/pnpm"),
    ]);
    assert_eq!(
        physical_pnpm_home(&env, Path::new("/h")),
        PathBuf::from("no-such-relative-directory/pnpm")
    );
}

#[test]
fn each_route_searches_its_own_directories() {
    let env = EnvMap::from_pairs(&[("HOME", "/h")]);
    let scope = repo_scope(Path::new("/w"), &env).expect("a scope");
    let root = scope.toolchain_root.clone();
    assert_eq!(
        bin_search_dirs(&sample_tool("cargo:fd-find"), &scope, &env, &[], None),
        vec![
            root.join(CARGO_NAMESPACE)
                .join("fd-find")
                .join("1.2.3")
                .join("bin")
        ],
        "a third-party crate is searched in its locked version's own root, never in $CARGO_HOME/bin"
    );
    assert_eq!(
        bin_search_dirs(
            &sample_tool("cargo:monochromatic-chromapm"),
            &scope,
            &env,
            &[],
            None
        ),
        vec![
            root.join(CARGO_NAMESPACE)
                .join("monochromatic-chromapm")
                .join(CURRENT_LINK_NAME)
                .join("bin")
        ],
        "a repository-published crate is searched through its current link"
    );
    assert_eq!(
        bin_search_dirs(&sample_tool("node"), &scope, &env, &[], None),
        vec![root.join("node").join("1.2.3")]
    );
    let extra = vec![PathBuf::from("/extra")];
    assert_eq!(
        bin_search_dirs(&sample_tool("pnpm"), &scope, &env, &extra, None),
        vec![
            scope.toolchain_bin_dir.clone(),
            PathBuf::from("/h/.local/bin"),
            PathBuf::from("/extra")
        ]
    );
    assert_eq!(
        bin_search_dirs(&sample_tool("npm:wrangler"), &scope, &env, &extra, None),
        vec![
            PathBuf::from("/extra"),
            PathBuf::from("/h/.local/share/pnpm"),
            root.join("node")
        ]
    );
    assert_eq!(
        bin_search_dirs(&sample_tool("pipx:slopo"), &scope, &env, &extra, None),
        vec![PathBuf::from("/h/.local/bin"), PathBuf::from("/extra")]
    );
    assert_eq!(
        bin_search_dirs(&sample_tool("rust"), &scope, &env, &[], None),
        vec![PathBuf::from("/h/.cargo/bin")],
        "a rustup-toolchain row searches the cargo bin directory and the toolchain the row names, and `/h` holds none"
    );
    let android = bin_search_dirs(&sample_tool("android-sdk"), &scope, &env, &[], None);
    assert_eq!(
        android[0],
        root.join("android-sdk")
            .join("23.0")
            .join("cmdline-tools")
            .join("23.0")
            .join("bin")
    );
    assert_eq!(
        android[1],
        root.join("android-sdk").join("23.0").join("platform-tools")
    );
}

#[test]
fn a_rustup_toolchain_row_searches_the_toolchain_directory_it_is_given_and_no_other() {
    let directory = scratch();
    let home = directory.path().join("home");
    let env = EnvMap::from_pairs(&[("HOME", home.to_str().expect("utf-8"))]);
    let scope = repo_scope(&directory.path().join("work"), &env).expect("a scope");
    let toolchains = home.join(".rustup").join("toolchains");
    let pinned = toolchains.join("nightly-2026-11-16-x86_64-unknown-linux-gnu");
    let older = toolchains.join("nightly-2026-11-11-x86_64-unknown-linux-gnu");
    let extended = toolchains.join("nightly-2026-11-16-custom");
    let foreign = toolchains.join("nightly-2026-11-16-aarch64-unknown-linux-gnu");
    fs::create_dir_all(pinned.join("bin")).expect("make the pin's bin");
    write_executable(&older.join("bin").join("rustc"));
    write_executable(&extended.join("bin").join("rustc"));
    write_executable(&foreign.join("bin").join("rustc"));
    assert_eq!(
        bin_search_dirs(&sample_tool("rust"), &scope, &env, &[], None),
        vec![home.join(".cargo").join("bin")],
        "a caller that did not ask rustup which toolchain the channel is hands the search no directory, and no name in `toolchains` is read"
    );
    let mut row = sample_tool("rust");
    row.declaration.package_id = Some("nightly-2026-11-16".to_string());
    assert_eq!(
        bin_search_dirs(&row, &scope, &env, &[], Some(&pinned.join("bin"))),
        vec![home.join(".cargo").join("bin"), pinned.join("bin")],
        "the one directory the caller was given, though three neighbours here extend the channel's name"
    );
    assert_eq!(
        bin_search_dirs(&row, &scope, &env, &[], Some(&extended.join("bin"))),
        vec![home.join(".cargo").join("bin"), extended.join("bin")],
        "a custom linked toolchain's directory is the link's own name, which is no host triple and no channel plus one"
    );
    assert!(
        !bin_search_dirs(&row, &scope, &env, &[], Some(&pinned.join("bin")))
            .contains(&older.join("bin")),
        "a toolchain older than the pin never answers, though its name sorts first"
    );
    assert!(
        !bin_search_dirs(&row, &scope, &env, &[], Some(&pinned.join("bin")))
            .contains(&foreign.join("bin")),
        "the same channel installed for another host triple is another toolchain and never answers"
    );
}

#[test]
fn a_non_executable_file_or_a_directory_is_not_a_binary() {
    let directory = scratch();
    let plain = directory.path().join("plain");
    fs::write(&plain, "data").expect("write");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&plain, fs::Permissions::from_mode(0o644)).expect("chmod");
        assert!(!is_executable(&plain));
    }
    assert!(!is_executable(directory.path()));
    assert!(!is_executable(&directory.path().join("missing")));
    let runnable = directory.path().join("runnable");
    write_executable(&runnable);
    assert!(is_executable(&runnable));
}

#[test]
fn the_search_finds_a_binary_nested_in_an_archive_layout_and_prefers_the_shallower_one() {
    let directory = scratch();
    write_executable(&directory.path().join("node-v1").join("bin").join("node"));
    assert_eq!(
        find_bin_under(directory.path(), "node"),
        Some(directory.path().join("node-v1").join("bin").join("node"))
    );
    write_executable(&directory.path().join("a").join("node"));
    assert_eq!(
        find_bin_under(directory.path(), "node"),
        Some(directory.path().join("a").join("node"))
    );
    assert_eq!(find_bin_under(directory.path(), "absent"), None);
}

#[test]
fn the_search_stops_below_the_depth_limit() {
    let directory = scratch();
    write_executable(
        &directory
            .path()
            .join("a")
            .join("b")
            .join("c")
            .join("d")
            .join("e")
            .join("tool"),
    );
    assert_eq!(find_bin_under(directory.path(), "tool"), None);
    write_executable(
        &directory
            .path()
            .join("a")
            .join("b")
            .join("c")
            .join("d")
            .join("tool"),
    );
    assert!(find_bin_under(directory.path(), "tool").is_some());
}

#[test]
fn the_search_finds_a_macos_app_or_jdk_program_below_its_bundle_folders() {
    let directory = scratch();
    write_executable(
        &directory
            .path()
            .join("cmake-4.5.2-macos-universal")
            .join("CMake.app")
            .join("Contents")
            .join("bin")
            .join("cmake"),
    );
    assert!(
        find_bin_under(directory.path(), "cmake").is_some(),
        "a macOS app bundle's Contents/bin program is found"
    );
    let java = scratch();
    write_executable(
        &java
            .path()
            .join("jdk-21.0.13.1+2")
            .join("Contents")
            .join("Home")
            .join("bin")
            .join("java"),
    );
    assert!(
        find_bin_under(java.path(), "java").is_some(),
        "a macOS JDK's Contents/Home/bin program is found"
    );
}

#[test]
fn find_tool_bin_looks_in_the_route_directories_of_the_scope() {
    let directory = scratch();
    let home = directory.path().join("home");
    let env = EnvMap::from_pairs(&[("HOME", home.to_str().expect("utf-8"))]);
    let scope = repo_scope(&directory.path().join("work"), &env).expect("a scope");
    assert_eq!(
        find_tool_bin(&sample_tool("cargo:fd-find"), "fd", &scope, &env, &[], None),
        None
    );
    write_executable(&home.join(".cargo").join("bin").join("fd"));
    assert_eq!(
        find_tool_bin(&sample_tool("cargo:fd-find"), "fd", &scope, &env, &[], None),
        None,
        "the shared cargo home is not searched for a cargo-binstall tool"
    );
    let own_root = scope
        .toolchain_root
        .join(CARGO_NAMESPACE)
        .join("fd-find")
        .join("1.2.3")
        .join("bin")
        .join("fd");
    write_executable(&own_root);
    assert_eq!(
        find_tool_bin(&sample_tool("cargo:fd-find"), "fd", &scope, &env, &[], None),
        Some(own_root)
    );
}

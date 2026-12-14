//! What:
//!  The state plan step 21's dependency arms prepare in the checkout:
//!  the registry dependency the pnpm arm installs from the home store,
//!  the Cargo workspace whose lock disagrees with its manifest,
//!  and the launcher record that names another checkout's lock.
//! Why:
//!  Each arm's subject is what the shipped repair does to one kind of state,
//!  so the state is made in one place and the arms,
//!  which are `binary_zfs_step_21_pnpm_and_cargo_arms.rs`'s and
//!  `binary_zfs_step_21_launcher_arm.rs`'s,
//!  only run the adds and read what came of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! theNodeProject(fixture); theCargoWorkspace(fixture); theLauncherState(fixture);
//! ```

#![cfg(target_os = "linux")]

use super::zfs_step_21_guest_fixture::Fixture;
use std::path::{
    Path,
    PathBuf,
};

/// The pnpm the guest driver installed,
/// which the repair finds on the fixture's search path.
pub(super) const PNPM: &str = "/usr/local/bin/pnpm";

/// The Node the pnpm arm resolves one dependency through,
/// which is what a relink that did not happen fails at.
const NODE: &str = "/usr/bin/node";

/// The guest's Cargo,
/// which the repair finds on the fixture's search path.
pub(super) const CARGO: &str = "/root/.cargo/bin/cargo";

/// The tar a control round extracts,
/// taken once from the checkout's own `node_modules`,
/// so both arms of a round start from the same bytes.
pub(super) const PRISTINE_MODULES: &str = "/root/step21-node-modules.tar";

/// Where the fixture writes the argument lines of every stand-in `chromapm`
/// start.
pub(super) const CHROMAPM_START_LOG: &str = "/root/step21-chromapm-start.log";

/// The folder a lock of another checkout hangs under,
/// which the launcher arm's record names.
pub(super) const ELSEWHERE: &str = "/root/step21-elsewhere";

/// The Node project the pnpm arm adds a worktree of.
/// Its one dependency is a package the npm registry names,
/// so the bytes an offline install reads are a registry's own,
/// and the store that holds them is the home store.
const PACKAGE: &str = "{\n  \"name\": \"step21-fixture\",\n  \"private\": true,\n  \"version\": \"0.0.0\",\n  \"dependencies\": {\n    \"is-odd\": \"^3.0.1\"\n  }\n}\n";

/// What:
///  The settings the project installs with,
///  which are the three the repository itself states.
/// Why:
///  pnpm keeps its own store inside a project that names no store,
///  because it cannot hard link out of the home store,
///  so an arm without these settings measures that store,
///  which is the state issue 6681 measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settings = 'packageImportMethod: clone-or-copy\nstoreDir: ${HOME}/.local/share/pnpm/store\nvirtualStoreType: global\n';
/// ```
const PNPM_SETTINGS: &str = "packageImportMethod: clone-or-copy\nstoreDir: ${HOME}/.local/share/pnpm/store\nvirtualStoreType: global\n";

/// The one dependency the pnpm and queued arms resolve after their install,
/// so a relink that never ran is a failure and not a silence.
const RESOLVED: &str = "is-odd";

/// The folder the design keeps the one pnpm store in,
/// under the home every install of a round runs with
/// (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
/// section "Dependency repair and watchers",
/// which names `${HOME}/.local/share/pnpm/store`).
pub(super) const STORE_FROM_HOME: &str = ".local/share/pnpm/store";

/// The workspace manifest the Cargo arm's fixture holds.
const WORKSPACE_MANIFEST: &str =
    "[workspace]\nmembers = [\"crates/one\", \"crates/two\"]\nresolver = \"2\"\n";

/// The root member's manifest,
/// depending on its sibling through the workspace.
const ONE_MANIFEST: &str = "[package]\nname = \"one\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\ntwo = { path = \"../two\" }\n";

/// The sibling the lock does not name,
/// which is what makes the clean rewrite the lock.
const TWO_MANIFEST: &str = "[package]\nname = \"two\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

/// The one source file of the root member.
const ONE_SOURCE: &str = "/// One fixture crate.\npub fn one() -> u32 {\n    return 2;\n}\n";

/// The one source file of the sibling.
const TWO_SOURCE: &str =
    "/// The sibling the lock does not name.\npub fn two() -> u32 {\n    return 3;\n}\n";

/// The lock file the toolchain arm declares a launcher for.
const TOOLCHAIN_LOCK: &str =
    "{\"schemaVersion\":1,\"tools\":{\"step21:own\":{\"bins\":[\"own\"]}}}\n";

/// The launcher name the toolchain arm's lock declares.
pub(super) const LAUNCHER: &str = "own";

/// A stand-in `chromapm`,
/// which is no real installer:
/// it records its arguments,
/// prints the summary line a real install prints,
/// and writes the record of the name its own lock declares.
/// It is a stand-in,
/// and nothing here claims what a real `chromapm` does beyond that summary
/// line,
/// which is the one the program's own report builds
/// (`package/chromapm/cli/src/toolchain/sync_report_text.rs`,
/// the format string `chromapm install: {} installed, {} unchanged, {} failed`).
const CHROMAPM_STAND_IN: &str = "#!/bin/sh\nprintf '%s|%s|%s\\n' \"$*\" \"$(pwd -P)\" \"$MONOCHROMATIC_WORKTREE_ROOT\" >> /root/step21-chromapm-start.log\necho 'chromapm install: 1 installed, 2 unchanged, 0 failed'\nprintf '{\"toolId\":\"step21:own\",\"lockFile\":\"%s/chromapm.lock.json\",\"real\":\"/tools/own\",\"scope\":\"repo\"}\\n' \"$MONOCHROMATIC_WORKTREE_ROOT\" > \"$MONOCHROMATIC_WORKTREE_ROOT/.cache/toolchain-launchers/own.launch\"\nexit 0\n";

/// What:
///  The one store both arms of a round install from,
///  named from the home the fixture's commands run with.
/// Why:
///  An offline install reads one store and nothing else,
///  so which store answered is this arm's subject,
///  and never a detail of the machine it ran on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const store = join(fixture.homeFolder(), '.local/share/pnpm/store');
/// ```
fn the_store(fixture: &Fixture) -> PathBuf {
    return fixture.home_folder().join(STORE_FROM_HOME);
}

/// What:
///  The specifier the committed lockfile gives one dependency,
///  which names a registry range or a path the project carries.
/// Why:
///  `package.json` states the project's wish,
///  and the lockfile states what pnpm resolved,
///  so the lockfile is the one file that says where the bytes came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const block = lockfile.split('\n').slice(after('importers:'), before(anything unindented));
/// const at = block.findIndex((line) => line.trim() === `${dependency}:`);
/// return block.slice(at, at + 4).find((line) => line.trim().startsWith('specifier:')).split(':')[1].trim();
/// ```
fn the_specifier_of(
    lockfile: &str,
    dependency: &str,
) -> String {
    let named: String = format!("{dependency}:");
    let mut among_the_importers: bool = false;
    let mut at_the_dependency: bool = false;
    for line in lockfile.lines() {
        if !among_the_importers {
            among_the_importers = line.trim() == "importers:";
            continue;
        }
        // An importer's block holds blank lines between entries, and it ends at the first line a top-level key starts.
        if line.trim().is_empty() {
            continue;
        }
        if !line.starts_with(' ') {
            break;
        }
        let trimmed: &str = line.trim();
        if !at_the_dependency {
            at_the_dependency = trimmed == named;
            continue;
        }
        if let Some(specifier) = trimmed.strip_prefix("specifier:") {
            return specifier.trim().to_string();
        }
    }
    panic!("the lockfile gives no specifier for {dependency}: {lockfile}");
}

/// Whether what one specifier resolved to came from a package registry,
/// which a path the project carries does not.
/// Why:
///  A specifier names bytes this repository already holds,
///  where its prefix is one of `file:`,
/// `link:` or `workspace:`,
///  and an arm that read such a specifier says nothing about a registry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isRegistry = (specifier) => !['file:', 'link:', 'workspace:'].some((prefix) => specifier.startsWith(prefix));
/// ```
fn came_from_the_registry(specifier: &str) -> bool {
    return !["file:", "link:", "workspace:"]
        .iter()
        .any(|prefix| return specifier.starts_with(*prefix));
}

/// What:
///  The folder inside the store an installed dependency really sits in,
///  read by following the link pnpm made for it.
/// Why:
///  An offline install leaves no network traffic to read,
///  so the folder its own link names is the one evidence of the store's bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const modules = join(project, 'node_modules'); const target = readlinkSync(join(modules, dependency));
/// return realpathSync(isAbsolute(target) ? target : join(modules, target));
/// ```
fn the_store_behind(
    project: &Path,
    dependency: &str,
) -> PathBuf {
    let modules: PathBuf = project.join("node_modules");
    let entry: PathBuf = modules.join(dependency);
    let target: PathBuf = std::fs::read_link(entry.as_path()).unwrap_or_else(|error| {
        panic!(
            "{} is no link of {}: {error}",
            dependency,
            project.display()
        )
    });
    let absolute: PathBuf = if target.is_absolute() {
        target
    } else {
        modules.join(target)
    };
    // The link's own text is kept before the path is moved into the read, because the refusal below names it.
    let shown: String = absolute.display().to_string();
    return std::fs::canonicalize(absolute.as_path())
        .unwrap_or_else(|error| panic!("the store link {shown} does not resolve: {error}"));
}

/// What:
///  The words both arms print for what their install came to:
///  the dependency the lockfile names,
///  and the store its bytes came from,
///  after refusing a dependency no registry names,
///  and a store that is not the design's.
/// Why:
///  The plan's arm is one home store and one lockfile,
///  and an arm that read a project's own store reports a time,
///  which is a time of an install the shipped repair never makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const specifier = specifierOf(lockfile, RESOLVED); assert(isRegistry(specifier)); const store = storeBehind(project, RESOLVED);
/// assert(isBelow(store, theStore())); assert(isBelow(require.resolve('./node_modules/is-odd'), store));
/// ```
pub(super) fn the_installation(
    fixture: &Fixture,
    project: &Path,
) -> String {
    let lockfile: String = std::fs::read_to_string(project.join("pnpm-lock.yaml"))
        .expect("the lockfile of the project being checked");
    let specifier: String = the_specifier_of(lockfile.as_str(), RESOLVED);
    assert!(
        came_from_the_registry(specifier.as_str()),
        "the dependency this arm installed is not one a registry names: the lockfile's specifier for {RESOLVED} is {specifier}"
    );
    let answered: PathBuf = the_store_behind(project, RESOLVED);
    let wanted: PathBuf = the_store(fixture);
    assert!(
        answered.starts_with(wanted.as_path()),
        "the install read a store that is not the home store {}: {}",
        wanted.display(),
        answered.display()
    );
    // Bare package lookup also searches the parent checkout. A missing or
    // dangling link in this project must fail even when its parent works.
    let relative = format!("./node_modules/{RESOLVED}");
    let resolved = fixture.run(
        Path::new(NODE),
        &["--print", "require.resolve(process.argv[1])", &relative],
        project,
    );
    let output = std::str::from_utf8(&resolved.stdout).expect("the fixture paths are text");
    let entry = Path::new(output.trim_end());
    assert!(
        entry.starts_with(&answered),
        "Node resolved {} outside the link {} of {}",
        entry.display(),
        answered.display(),
        project.display()
    );
    return format!(
        "dependency={RESOLVED} specifier={specifier} store={} resolves={}",
        wanted.display(),
        entry.display()
    );
}

/// What:
///  The node project the pnpm and queued arms prepare:
///  one dependency a registry names,
///  the settings that put its bytes in the home store,
///  its lockfile committed,
///  and its installed `node_modules` kept as the tar,
///  which both arms of a round start from.
/// Why:
///  The repair relinks a `node_modules` the clone carried,
///  so the store is warmed in the checkout by the one install that reads it,
///  and the bytes a control starts from are the same bytes,
///  not a second install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// commit({ 'package.json': manifest, 'pnpm-workspace.yaml': settings }); pnpmInstall(); commit({ 'pnpm-lock.yaml': lock }); tar('node_modules');
/// ```
pub(super) fn the_node_project(fixture: &Fixture) {
    fixture.commit(
        &[
            ("package.json", PACKAGE),
            ("pnpm-workspace.yaml", PNPM_SETTINGS),
            ("src/main.txt", "the node project\n"),
        ],
        "the node project",
    );
    // The store is warmed once, in the checkout, by the one install that reads the registry, so both arms of every round
    // install offline from it.
    fixture.run(Path::new(PNPM), &["install"], fixture.root());
    fixture.commit(&[], "the lockfile the registry answered");
    fixture.run(
        Path::new("/usr/bin/tar"),
        &["--create", "--file", PRISTINE_MODULES, "node_modules"],
        fixture.root(),
    );
}

/// What:
///  The Cargo workspace the Cargo and queued arms prepare:
///  a member depending on its sibling,
///  a built build directory the clone's snapshot carries,
///  and a lock the manifest no longer matches.
/// Why:
///  `cargo clean` rewrites a lock that disagrees with its manifest unless it is
///  given `--locked`,
///  and the add's own clean is not,
///  so every round has a lock for the repair to put back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// commit(manifests); cargo build --offline; stripTheSiblingFromTheLock(); commit(lock);
/// ```
pub(super) fn the_cargo_workspace(fixture: &Fixture) -> String {
    fixture.commit(
        &[
            ("Cargo.toml", WORKSPACE_MANIFEST),
            ("crates/one/Cargo.toml", ONE_MANIFEST),
            ("crates/one/src/lib.rs", ONE_SOURCE),
            ("crates/two/Cargo.toml", TWO_MANIFEST),
            ("crates/two/src/lib.rs", TWO_SOURCE),
            ("src/main.txt", "the cargo workspace\n"),
        ],
        "the cargo workspace",
    );
    fixture.run(Path::new(CARGO), &["build", "--offline"], fixture.root());
    let complete: String =
        std::fs::read_to_string(fixture.root().join("Cargo.lock")).expect("the lock Cargo wrote");
    let stripped: String = without_the_sibling(complete.as_str());
    assert_ne!(
        stripped, complete,
        "the lock Cargo wrote names no sibling to strip"
    );
    std::fs::write(fixture.root().join("Cargo.lock"), stripped.as_bytes())
        .expect("the lock without the sibling");
    fixture.commit(&[], "the lock the manifest no longer matches");
    return stripped;
}

/// What:
///  A lock whose bytes do not name the sibling,
///  which the clean of a lockless manifest rewrites.
/// Why:
///  `cargo clean` refuses a stale lock only with `--locked`,
///  and the add's own clean does not pass it,
///  so the lock it rewrites is the one the arm has to displace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = text.split('[[package]]').filter((part) => !part.includes('name = "two"')).join('[[package]]');
/// ```
pub(super) fn without_the_sibling(text: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    for part in text.split("[[package]]") {
        if part.contains("name = \"two\"") {
            continue;
        }
        kept.push(part);
    }
    return kept.join("[[package]]");
}

/// What:
///  The launcher arm's state in the checkout:
///  a lock that declares one launcher,
///  a record naming another checkout's lock,
///  and the worktree's own stand-in `chromapm`.
/// Why:
///  The repair rewrites the links of a worktree whose records name another
///  lock,
///  and the program is the one the worktree's own link names when the search
///  path holds none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeLock(); writeRecord(ELSEWHERE); writeStandIn('.cache/toolchain-bin/chromapm');
/// ```
pub(super) fn the_launcher_state(fixture: &Fixture) {
    fixture.commit(
        &[
            ("chromapm.lock.json", TOOLCHAIN_LOCK),
            ("src/main.txt", "the toolchain\n"),
        ],
        "the toolchain lock",
    );
    std::fs::create_dir_all(ELSEWHERE).expect("the other checkout's folder");
    std::fs::write(
        Path::new(ELSEWHERE).join("chromapm.lock.json"),
        TOOLCHAIN_LOCK.as_bytes(),
    )
    .expect("the other checkout's lock");
    let launchers: PathBuf = fixture.root().join(".cache").join("toolchain-launchers");
    std::fs::create_dir_all(launchers.as_path()).expect("the launcher folder");
    std::fs::write(
        launchers.join(format!("{LAUNCHER}.launch")),
        format!(
            "{{\"toolId\":\"step21:own\",\"lockFile\":\"{ELSEWHERE}/chromapm.lock.json\",\"real\":\"/tools/own\",\"scope\":\"repo\"}}\n"
        )
        .as_bytes(),
    )
    .expect("the record naming another lock");
    let bin: PathBuf = fixture.root().join(".cache").join("toolchain-bin");
    std::fs::create_dir_all(bin.as_path()).expect("the toolchain bin folder");
    let stand_in: PathBuf = bin.join("chromapm");
    std::fs::write(stand_in.as_path(), CHROMAPM_STAND_IN.as_bytes()).expect("the stand-in");
    std::fs::set_permissions(
        stand_in.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("the stand-in's mode");
}

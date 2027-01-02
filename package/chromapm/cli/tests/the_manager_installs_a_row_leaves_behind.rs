//! End-to-end tests of the installs this tool made through a package manager,
//! run through the built `chromapm` binary:
//! a row whose channel moves keeps the earlier installs,
//! an install a manager shares leaves only when no known lock names it,
//! and a dated nightly belongs to `cargo-shadow lean`.
//! What:
//! A disposable home and a two-worktree Git repository,
//! stand-ins for `pnpm`,
//! `uv`,
//! `rustup` and the `bin` CLI on `PATH`,
//! and the record the built binary writes through them.
//! Why:
//! The plan of the retirement reads other scopes' locks,
//! and those are the locks of the worktrees `git worktree list` reports,
//! so the fixture has to be a Git repository with a worktree rather than a lone directory.
//! Nothing here reads or writes this account's `~/.config`,
//! `~/.local`,
//! `~/.cargo`,
//! `~/.rustup`,
//! pnpm or uv folders:
//! every run gets `env_clear` and each of those variables pinned inside the fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = Fixture.new();
//! fixture.writeScope(fixture.root, ['npm:wrangler', 'pipx:slopo', 'rust', 'ripgrep']);
//! fixture.run(fixture.root, ['install']);
//! ```

use monochromatic_empty_home as _;

use std::fs;

use serde_json::Value;

use chromapm::toolchain::lock::{
    parse_lock,
    render_lock,
};
use chromapm::toolchain::scope::ScopeKind;
use chromapm::toolchain::scope::{
    LOCK_FILE_NAME,
    PLAN_FILE_NAME,
};

use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

/// The row that installs through `pnpm add --global`.
const PNPM_ROW: &str = "npm:wrangler";
/// The row that installs through `uv tool install`.
const UV_ROW: &str = "pipx:slopo";
/// The row that installs a rustup toolchain.
const RUST_ROW: &str = "rust";
/// The row that installs through the `bin` CLI.
const BIN_ROW: &str = "ripgrep";
/// The rows that install the managers themselves,
/// which the routes that call `pnpm`,
/// `uv` and `bin` find through their own lock entries:
/// each is an archive row whose install the fixture lays down,
/// so no download runs.
const MANAGER_ROWS: [&str; 3] = ["bin", "uv", "pnpm"];

/// The channel the first round installs,
/// the one the daily update moves it to,
/// and a numbered release no `cargo-shadow lean` run retires.
const FIRST_CHANNEL: &str = "nightly-2026-10-30";
const SECOND_CHANNEL: &str = "nightly-2026-10-31";
/// A numbered release row:
/// not a dated nightly,
/// so its toolchain's retirement is this tool's.
const RELEASE_CHANNEL: &str = "1.85.0";
/// The host triple the stand-in `rustup` names a toolchain by.
const TRIPLE: &str = "x86_64-unknown-linux-gnu";
/// The version the lock pins for each manager's package.
const PACKAGE_VERSION: &str = "1.2.3";

/// What:
/// A stand-in for `rustup`:
/// it records every call,
/// creates the toolchain directory its `install` says it installed,
/// and answers `which` from a marker a removal writes.
/// Why:
/// The case has to show a channel that moved without a real rustup and without the network;
/// `which` is the one query the tool reads a toolchain's directory from,
/// so a marker beside the toolchain is what makes a removed channel read as absent.
/// The stand-in says so where it is defined:
/// its answers are the shapes `observe_rustup_toolchain` and `Context::the_toolchains_bin_dir` read,
/// not captures of a program this test starts.
const STANDIN_RUSTUP: &str = "#!/bin/sh
set -u
printf 'rustup %s\\n' \"$*\" >> \"$CASE_LOG\"
tools=$RUSTUP_HOME/toolchains
channel=
for argument in \"$@\"; do
  channel=$argument
done
case \"$1\" in
  show)
    # The first line `rustup show` prints (src/cli/rustup_mode.rs, `show`), which is the tuple
    # `rustup toolchain uninstall` resolves a channel with. A run that cannot read it keeps every rustup entry
    # (F2 of the second-pass read of 0.2.7-alpha.29), so this stand-in answers it.
    printf 'Default host: %s\\nrustup home:  %s\\n' \"$CASE_TRIPLE\" \"$RUSTUP_HOME\"
    exit 0
    ;;
  toolchain)
    case \"$2\" in
      install)
        mkdir --parents \"$tools/$channel-$CASE_TRIPLE/bin\"
        printf '#!/bin/sh\\n' > \"$tools/$channel-$CASE_TRIPLE/bin/rustc\"
        chmod +x \"$tools/$channel-$CASE_TRIPLE/bin/rustc\"
        ;;
      uninstall)
        : > \"$CASE_STATE/rustup-removed-$channel\"
        mv \"$tools/$channel-$CASE_TRIPLE\" \"$CASE_STATE/uninstalled-$channel\" 2>/dev/null || :
        ;;
      list)
        for installed in \"$tools\"/*/; do
          [ -d \"$installed\" ] || continue
          printf '%s\\n' \"$(basename \"$installed\")\"
        done
        ;;
    esac
    exit 0
    ;;
  component)
    exit 0
    ;;
  which)
    toolchain=$3
    if [ -e \"$CASE_STATE/rustup-removed-$toolchain\" ]; then
      printf 'error: toolchain %s is not installed\\n' \"$toolchain\" >&2
      exit 1
    fi
    if [ -x \"$tools/$toolchain-$CASE_TRIPLE/bin/rustc\" ]; then
      printf '%s\\n' \"$tools/$toolchain-$CASE_TRIPLE/bin/rustc\"
      exit 0
    fi
    printf 'error: toolchain %s is not installed\\n' \"$toolchain\" >&2
    exit 1
    ;;
esac
exit 0
";

/// What:
/// A stand-in for `pnpm`:
/// `add --global` writes the package's shim and records it,
/// `list --global` prints every package its state holds,
/// and `remove --global` makes the listing read as empty.
/// Why:
/// The retirement asks the manager what it lists and reads the answer back after a removal,
/// so the listing has to change with the manager's own state,
/// and a case moves a row from uv to pnpm,
/// which needs a package other than the fixture's first.
/// A marker file in the state folder makes `add` refuse,
/// which is how a case needs a failed install;
/// the stand-in says so where it is defined.
const STANDIN_PNPM: &str = "#!/bin/sh
set -u
printf 'pnpm %s\\n' \"$*\" >> \"$CASE_LOG\"
case \"$1\" in
  add)
    if [ -e \"$CASE_STATE/pnpm-refuses\" ]; then
      printf 'ERR_PNPM_FIXTURE_REFUSED  the stand-in refuses every install while its marker stands\\n' >&2
      exit 1
    fi
    name=${3%@*}
    mkdir --parents \"$PNPM_HOME\"
    printf '#!/bin/sh\\n' > \"$PNPM_HOME/$name\"
    chmod +x \"$PNPM_HOME/$name\"
    : > \"$CASE_STATE/pnpm-installed-$name\"
    exit 0
    ;;
  remove)
    : > \"$CASE_STATE/pnpm-removed-$3\"
    exit 0
    ;;
  list)
    printf '[{\"dependencies\": {'
    first=1
    for marker in \"$CASE_STATE\"/pnpm-installed-*; do
      [ -e \"$marker\" ] || continue
      name=${marker##*/pnpm-installed-}
      [ -e \"$CASE_STATE/pnpm-removed-$name\" ] && continue
      [ $first = 1 ] || printf ','
      first=0
      printf '\"%s\": {\"version\": \"%s\"}' \"$name\" \"$CASE_PACKAGE_VERSION\"
    done
    printf '}}]\\n'
    exit 0
    ;;
esac
exit 0
";

/// What:
/// A stand-in for `uv`:
/// `tool install` writes the tool's program and records it,
/// `tool list` prints it until `tool uninstall` ran.
/// Why:
/// Same reason as the `pnpm` stand-in:
/// the removal is read back through the listing.
const STANDIN_UV: &str = "#!/bin/sh
set -u
printf 'uv %s\\n' \"$*\" >> \"$CASE_LOG\"
case \"$1 $2\" in
  'tool install')
    mkdir --parents \"$UV_TOOL_BIN_DIR\"
    printf '#!/bin/sh\\n' > \"$UV_TOOL_BIN_DIR/slopo\"
    chmod +x \"$UV_TOOL_BIN_DIR/slopo\"
    : > \"$CASE_STATE/uv-installed-slopo\"
    exit 0
    ;;
  'tool uninstall')
    : > \"$CASE_STATE/uv-removed-slopo\"
    exit 0
    ;;
  'tool list')
    if [ ! -e \"$CASE_STATE/uv-installed-slopo\" ] || [ -e \"$CASE_STATE/uv-removed-slopo\" ]; then
      exit 0
    fi
    printf 'slopo v%s\\n- slopo\\n' \"$CASE_PACKAGE_VERSION\"
    exit 0
    ;;
esac
exit 0
";

/// What:
/// A stand-in for the `bin` CLI:
/// `install` writes the program into the folder its configuration names,
/// `list` prints one row per program that is there,
/// and `remove` takes one program's row away.
/// Why:
/// The route reads a program back from `bin list`,
/// and the retirement reads the same listing,
/// so the listing is what the fixture's stand-in has to keep true.
/// `bin list` prints columns separated by two spaces,
/// which is the shape `parse_bin_list` reads.
const STANDIN_BIN: &str = "#!/bin/sh
set -u
printf 'bin %s\\n' \"$*\" >> \"$CASE_LOG\"
case \"$1\" in
  install)
    program=rg
    mkdir --parents \"$CASE_TOOLCHAIN_BIN\"
    printf '#!/bin/sh\\n' > \"$CASE_TOOLCHAIN_BIN/$program\"
    chmod +x \"$CASE_TOOLCHAIN_BIN/$program\"
    : > \"$CASE_STATE/bin-installed-$program\"
    exit 0
    ;;
  remove)
    for named in \"$@\"; do
      [ \"$named\" = remove ] && continue
      : > \"$CASE_STATE/bin-removed-$(basename \"$named\")\"
    done
    exit 0
    ;;
  list)
    if [ ! -e \"$CASE_STATE/bin-installed-rg\" ] || [ -e \"$CASE_STATE/bin-removed-rg\" ]; then
      exit 0
    fi
    printf '%s/rg  14.1.0  https://example.test  ok\\n' \"$CASE_TOOLCHAIN_BIN\"
    exit 0
    ;;
esac
exit 0
";

/// One row of the fixture's plan and lock.
struct Row {
    /// The tool id.
    id: &'static str,
    /// The request text.
    request: &'static str,
    /// The route the row installs by.
    route: &'static str,
    /// The manager the route names,
    /// where the route takes one.
    manager: Option<&'static str>,
    /// The package or channel the row names,
    /// where it names one.
    package_id: Option<String>,
    /// The programs the row declares.
    bins: Vec<&'static str>,
}

/// What:
/// The rows of the fixture,
/// with `channel` as the rust row's channel.
/// Why:
/// The two rounds differ only in that channel and in which rows are declared,
/// so one builder writes both the plan and the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rows(channel: string): Row[]
/// ```
fn rows(
    channel: &str,
    moved_to_pnpm: bool,
) -> Vec<Row> {
    return vec![
        Row {
            id: PNPM_ROW,
            request: "npm:wrangler@1.2.3",
            route: "pnpm",
            manager: Some("pnpm"),
            package_id: Some("wrangler".to_string()),
            bins: vec!["wrangler"],
        },
        Row {
            id: UV_ROW,
            request: if moved_to_pnpm {
                "npm:slopo@1.2.3"
            } else {
                "pipx:slopo@1.2.3"
            },
            route: if moved_to_pnpm { "pnpm" } else { "uv" },
            manager: Some(if moved_to_pnpm { "pnpm" } else { "uvx" }),
            package_id: Some("slopo".to_string()),
            bins: vec!["slopo"],
        },
        Row {
            id: RUST_ROW,
            request: "rust@nightly",
            route: "rustup-toolchain",
            manager: Some("rustup"),
            package_id: Some(channel.to_string()),
            bins: vec!["rustc"],
        },
        Row {
            id: BIN_ROW,
            request: "github:BurntSushi/ripgrep@14.1.0",
            route: "bin-sourced",
            manager: None,
            package_id: None,
            bins: vec!["rg"],
        },
        Row {
            id: "bin",
            request: "github:marcosnils/bin@0.29.4",
            route: "archive",
            manager: None,
            package_id: None,
            bins: vec!["bin"],
        },
        Row {
            id: "uv",
            request: "github:astral-sh/uv@0.9.1",
            route: "archive",
            manager: None,
            package_id: None,
            bins: vec!["uv"],
        },
        Row {
            id: "pnpm",
            request: "github:pnpm/pnpm@10.1.0",
            route: "archive",
            manager: None,
            package_id: None,
            bins: vec!["pnpm"],
        },
    ];
}

/// The version the fixture's lock pins for one row.
fn version_of(
    id: &str,
    channel: &str,
) -> String {
    return match id {
        RUST_ROW => channel.to_string(),
        BIN_ROW => "14.1.0".to_string(),
        "bin" => "0.29.4".to_string(),
        // A version no dated channel could be mistaken for, so the manager rows are plain archive versions.
        "uv" | "pnpm" => "1.2.3".to_string(),
        _ => PACKAGE_VERSION.to_string(),
    };
}

/// The artifact row a `bin-sourced` row needs,
/// from a release download URL.
fn artifacts_of(id: &str) -> Value {
    let url: String = match id {
        BIN_ROW => {
            "https://github.com/BurntSushi/ripgrep/releases/download/14.1.0/ripgrep-14.1.0-x86_64-unknown-linux-musl.tar.gz".to_string()
        }
        "bin" => "https://example.test/bin-0.29.4.tar.gz".to_string(),
        "uv" => "https://example.test/uv-0.9.1.tar.gz".to_string(),
        "pnpm" => "https://example.test/pnpm-10.1.0.tar.gz".to_string(),
        _ => return Value::Object(serde_json::Map::new()),
    };
    let mut row: serde_json::Map<String, Value> = serde_json::Map::new();
    row.insert("url".to_string(), Value::from(url));
    row.insert(
        "sha256".to_string(),
        Value::from("439e9c438acdf6a6ffe47418da709153d66c4bed812e30a473faacb107dd2791"),
    );
    let mut artifacts: serde_json::Map<String, Value> = serde_json::Map::new();
    artifacts.insert("linux-x64".to_string(), Value::Object(row));
    return Value::Object(artifacts);
}

/// What:
/// The plan and the signed lock of a scope,
/// holding only the rows whose ids are in `keep`.
/// Why:
/// The lock is the file the retirement reads,
/// and a hand-written one is accepted only with its digest,
/// so both files come from one builder and the lock is signed the way `update` signs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planAndLock(channel: string, keep: string[]): [string, string]
/// ```
fn plan_and_lock(
    channel: &str,
    keep: &[&str],
    moved_to_pnpm: bool,
) -> (String, String) {
    let mut plan_tools: serde_json::Map<String, Value> = serde_json::Map::new();
    let mut lock_tools: serde_json::Map<String, Value> = serde_json::Map::new();
    for row in rows(channel, moved_to_pnpm) {
        // The managers' own rows stay in every round: a scope that stopped declaring them would remove the programs
        // its other rows call, which is not what a round here is about.
        if !keep.contains(&row.id) && !MANAGER_ROWS.contains(&row.id) {
            continue;
        }
        let mut declared: serde_json::Map<String, Value> = serde_json::Map::new();
        declared.insert("request".to_string(), Value::from(row.request));
        declared.insert("route".to_string(), Value::from(row.route));
        if let Some(manager) = row.manager {
            declared.insert("manager".to_string(), Value::from(manager));
        }
        if let Some(package_id) = &row.package_id {
            declared.insert("packageId".to_string(), Value::from(package_id.as_str()));
        }
        declared.insert(
            "bins".to_string(),
            Value::Array(
                row.bins
                    .iter()
                    .map(|name| return Value::from(*name))
                    .collect(),
            ),
        );
        declared.insert("env".to_string(), Value::Object(serde_json::Map::new()));
        declared.insert("options".to_string(), Value::Object(serde_json::Map::new()));
        lock_tools.insert(row.id.to_string(), {
            let mut entry = declared.clone();
            entry.insert(
                "version".to_string(),
                Value::from(version_of(row.id, channel)),
            );
            entry.insert("artifacts".to_string(), artifacts_of(row.id));
            Value::Object(entry)
        });
        declared.remove("env");
        declared.remove("options");
        plan_tools.insert(row.id.to_string(), Value::Object(declared));
    }
    let mut plan: serde_json::Map<String, Value> = serde_json::Map::new();
    plan.insert("schemaVersion".to_string(), Value::from(1));
    plan.insert("tools".to_string(), Value::Object(plan_tools));
    let mut unsigned: serde_json::Map<String, Value> = serde_json::Map::new();
    unsigned.insert("schemaVersion".to_string(), Value::from(1));
    unsigned.insert(
        "generatedFrom".to_string(),
        Value::from("package/chromapm/cli/tests/the_manager_installs_a_row_leaves_behind.rs"),
    );
    unsigned.insert("tools".to_string(), Value::Object(lock_tools));
    let unsigned_text: String = format!("{}\n", Value::Object(unsigned));
    let parsed = parse_lock(ScopeKind::Repo, &unsigned_text, "the fixture's lock")
        .expect("the fixture's lock parses");
    return (
        format!("{}\n", Value::Object(plan)),
        render_lock(&parsed.lock),
    );
}

/// What:
/// A disposable home,
/// a Git repository with one worktree,
/// the four stand-ins,
/// and the log they write.
/// Why:
/// The retirement reads the registered worktrees' locks,
/// so the second scope has to be a real worktree of the same repository;
/// and every manager is a stand-in so no real one is started.
struct Fixture {
    /// Removes everything when the fixture drops.
    directory: tempfile::TempDir,
    /// The disposable home every run gets.
    home: PathBuf,
    /// The repository's main worktree,
    /// holding the plan and lock a run acts on.
    root: PathBuf,
    /// The repository's second worktree.
    other: PathBuf,
    /// The stand-ins `PATH` finds first.
    programs: PathBuf,
    /// Where the stand-ins keep what they installed and removed.
    state: PathBuf,
    /// Every call a stand-in received,
    /// one line per call.
    log: PathBuf,
}

/// The fixture's methods.
impl Fixture {
    /// What:
    /// The disposable repository,
    /// its worktree,
    /// and the stand-ins.
    /// Why:
    /// Every case starts from the same two scopes so the only difference between the arms is the round.
    fn new() -> Fixture {
        let directory: tempfile::TempDir =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
        let base: &Path = directory.path();
        let home: PathBuf = base.join("home");
        let root: PathBuf = base.join("root");
        let disk: PathBuf = base.join("disk");
        let other: PathBuf = disk.join("other");
        let programs: PathBuf = base.join("programs");
        let state: PathBuf = base.join("state");
        let log: PathBuf = base.join("calls.log");
        for folder in [&home, &root, &disk, &programs, &state] {
            fs::create_dir_all(folder).expect("make the fixture's directories");
        }
        write_script(&programs.join("rustup"), STANDIN_RUSTUP);
        write_script(&programs.join("pnpm"), STANDIN_PNPM);
        write_script(&programs.join("uv"), STANDIN_UV);
        write_script(&programs.join("bin"), STANDIN_BIN);
        git(base, &["init", "--quiet", root.to_str().expect("utf-8")]);
        git(
            &root,
            &[
                "-c",
                "user.email=fixture@example.test",
                "-c",
                "user.name=fixture",
                "commit",
                "--quiet",
                "--allow-empty",
                "--message=the fixture's first commit",
            ],
        );
        git(
            &root,
            &[
                "worktree",
                "add",
                "--quiet",
                "--detach",
                other.to_str().expect("utf-8"),
                "HEAD",
            ],
        );
        let fixture: Fixture = Fixture {
            directory,
            home,
            root,
            other,
            programs,
            state,
            log,
        };
        fixture.lay_down_the_managers();
        return fixture;
    }

    /// What:
    /// Lays down the three managers' own installs,
    /// so the route that calls one finds it under its row's search directory and no archive is downloaded.
    /// Why:
    /// The `pnpm`,
    /// `uv` and `bin-sourced` routes look their manager up through the lock entry a plan row gives it,
    /// never through `PATH` alone,
    /// and a download would put the network in the fixture.
    fn lay_down_the_managers(&self) {
        let root: PathBuf = self
            .directory
            .path()
            .join("data")
            .join("monochromatic-dev")
            .join("toolchain");
        for (id, name, script) in [
            ("bin", "bin", STANDIN_BIN),
            ("uv", "uv", STANDIN_UV),
            ("pnpm", "pnpm", STANDIN_PNPM),
        ] {
            let version: PathBuf = root.join(id).join(version_of(id, FIRST_CHANNEL));
            write_script(&version.join(name), script);
        }
    }

    /// Writes `keep`'s plan and signed lock as `scope`'s.
    fn write_scope(
        &self,
        scope: &Path,
        channel: &str,
        keep: &[&str],
    ) {
        self.write_scope_by(scope, channel, keep, false);
    }

    /// Records `scope` as a folder chromapm installed for,
    /// the way an install there does.
    /// Why:
    /// Another checkout's lock is one of the known locks only after that checkout has a folder record entry.
    fn record_scope(
        &self,
        scope: &Path,
    ) {
        let list: PathBuf = scope.join(".chromapm").join("environment.list");
        fs::create_dir_all(list.parent().expect("a parent")).expect("make the list's folder");
        fs::write(&list, "").expect("write an empty list");
        let allowed: Output = self.run(scope, &["allow", "--yes"]);
        assert_eq!(
            allowed.status.code(),
            Some(0),
            "allow records {scope:?}: {}{}",
            text(&allowed.stdout),
            text(&allowed.stderr)
        );
    }

    /// What:
    /// `write_scope`,
    /// with the uv row either installing through `uv` or moved to `pnpm`.
    /// Why:
    /// A row that moves to another route is the case the record's `superseded` list exists for,
    /// and the move has to be a real one on disk for the run to see it.
    fn write_scope_by(
        &self,
        scope: &Path,
        channel: &str,
        keep: &[&str],
        moved_to_pnpm: bool,
    ) {
        let (plan, lock) = plan_and_lock(channel, keep, moved_to_pnpm);
        fs::create_dir_all(scope).expect("make the scope");
        fs::write(scope.join(PLAN_FILE_NAME), plan).expect("write the plan");
        fs::write(scope.join(LOCK_FILE_NAME), lock).expect("write the lock");
    }

    /// What:
    /// The toolchain root's `bin` directory,
    /// which is where the `bin` CLI's stand-in downloads into.
    /// Why:
    /// The fixture's data home is the disposable one,
    /// so the path is derivable and no run has to report it.
    fn toolchain_bin(&self) -> PathBuf {
        return self
            .directory
            .path()
            .join("data")
            .join("monochromatic-dev")
            .join("toolchain")
            .join("bin");
    }

    /// What:
    /// The environment every run gets.
    /// Why:
    /// `env_clear` is what keeps this account's managers out of the run,
    /// and each variable the brief names is pinned inside the fixture rather than inherited.
    fn environment(&self) -> Vec<(String, String)> {
        let base: PathBuf = self.directory.path().join("");
        return vec![
            ("HOME".to_string(), self.home.to_string_lossy().to_string()),
            (
                "PATH".to_string(),
                format!("{}:/usr/bin:/bin", self.programs.display()),
            ),
            (
                "XDG_CONFIG_HOME".to_string(),
                base.join("config").to_string_lossy().to_string(),
            ),
            (
                "XDG_DATA_HOME".to_string(),
                base.join("data").to_string_lossy().to_string(),
            ),
            (
                "CARGO_HOME".to_string(),
                base.join("cargo").to_string_lossy().to_string(),
            ),
            (
                "RUSTUP_HOME".to_string(),
                base.join("rustup").to_string_lossy().to_string(),
            ),
            (
                "PNPM_HOME".to_string(),
                base.join("pnpm").to_string_lossy().to_string(),
            ),
            (
                "UV_TOOL_DIR".to_string(),
                base.join("uv-tools").to_string_lossy().to_string(),
            ),
            (
                "UV_TOOL_BIN_DIR".to_string(),
                base.join("uv-bin").to_string_lossy().to_string(),
            ),
            (
                "CASE_LOG".to_string(),
                self.log.to_string_lossy().to_string(),
            ),
            (
                "CASE_STATE".to_string(),
                self.state.to_string_lossy().to_string(),
            ),
            ("CASE_TRIPLE".to_string(), TRIPLE.to_string()),
            (
                "CASE_PACKAGE_VERSION".to_string(),
                PACKAGE_VERSION.to_string(),
            ),
            (
                "CASE_TOOLCHAIN_BIN".to_string(),
                self.toolchain_bin().to_string_lossy().to_string(),
            ),
        ];
    }

    /// Runs the built binary in `working` with the fixture's environment.
    fn run(
        &self,
        working: &Path,
        arguments: &[&str],
    ) -> Output {
        let mut command: Command = Command::new(env!("CARGO_BIN_EXE_chromapm"));
        command.args(arguments).current_dir(working).env_clear();
        for (name, value) in self.environment() {
            command.env(name, value);
        }
        return command.output().expect("run chromapm");
    }

    /// What:
    /// Empties the log,
    /// so the next run's calls are the only ones a case reads.
    /// Why:
    /// A case about one round has to name that round's calls.
    fn forget_calls(&self) {
        fs::write(&self.log, "").expect("empty the log");
    }

    /// What:
    /// Every line the stand-ins recorded,
    /// in order.
    /// Why:
    /// The case's point is which manager calls the run made,
    /// and a removal is one of them.
    fn calls(&self) -> Vec<String> {
        return match fs::read_to_string(&self.log) {
            Ok(text) => text.lines().map(str::to_string).collect(),
            Err(_) => Vec::new(),
        };
    }

    /// The record one scope wrote,
    /// as the JSON text of the file.
    fn record_of(
        &self,
        scope: &Path,
    ) -> String {
        let file: PathBuf = scope
            .join(".cache")
            .join("chromapm-launchers")
            .join(".manager-installs.json");
        return fs::read_to_string(&file).unwrap_or_default();
    }
}

/// What:
/// Writes `content` as a program at `path`,
/// with its execute bits set.
/// Why:
/// A program is started through its interpreter,
/// and running git here is plain `git`,
/// which is the one this repository's guards are not asked about.
fn write_script(
    path: &Path,
    content: &str,
) {
    fs::create_dir_all(path.parent().expect("a parent directory"))
        .expect("make the program's folder");
    fs::write(path, content).expect("write the program");
    #[cfg(unix)]
    {
        /// Imports `PermissionsExt` from `std::os::unix::fs`.
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(path)
            .expect("the program's metadata")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path, permissions).expect("set the program's execute bits");
    }
}

/// Runs `git` in `working` and fails the test when it refuses.
fn git(
    working: &Path,
    arguments: &[&str],
) {
    let output: Output = Command::new("git")
        .args(arguments)
        .current_dir(working)
        .env(
            "GIT_CONFIG_GLOBAL",
            monochromatic_empty_home::FIXTURE_GLOBAL_CONFIG,
        )
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .expect("run git");
    assert!(
        output.status.success(),
        "git {arguments:?} failed: {}",
        text(&output.stderr)
    );
}

/// The output as text.
fn text(bytes: &[u8]) -> String {
    return String::from_utf8_lossy(bytes).to_string();
}

#[test]
fn a_rust_row_whose_channel_moved_keeps_the_earlier_toolchain() {
    let fixture = Fixture::new();
    fixture.write_scope(&fixture.root, FIRST_CHANNEL, &[RUST_ROW]);
    fixture.write_scope(&fixture.other, FIRST_CHANNEL, &[RUST_ROW]);
    let first: Output = fixture.run(&fixture.root, &["install"]);
    let first_text: String = text(&first.stdout) + &text(&first.stderr);
    assert_eq!(first.status.code(), Some(0), "{first_text}");
    assert!(
        fixture.record_of(&fixture.root).contains(FIRST_CHANNEL),
        "the install of the row is recorded: {}",
        fixture.record_of(&fixture.root)
    );

    // The other scope moves to the next nightly and installs it: it is the machinery a later run finds already there,
    // which is why the moved row's own install rewrites no record.
    fixture.write_scope(&fixture.other, SECOND_CHANNEL, &[RUST_ROW]);
    let other: Output = fixture.run(&fixture.other, &["install"]);
    let other_text: String = text(&other.stdout) + &text(&other.stderr);
    assert_eq!(other.status.code(), Some(0), "{other_text}");
    fixture.forget_calls();

    fixture.write_scope(&fixture.root, SECOND_CHANNEL, &[RUST_ROW]);
    let moved: Output = fixture.run(&fixture.root, &["install"]);
    let moved_text: String = text(&moved.stdout) + &text(&moved.stderr);
    assert!(
        !fixture.calls().iter().any(|call| {
            return call.starts_with(&format!("rustup toolchain uninstall {FIRST_CHANNEL}"));
        }),
        "the row still asks for a rustup toolchain, so the earlier one is not uninstalled: {:?}",
        fixture.calls()
    );
    assert_eq!(moved.status.code(), Some(0), "{moved_text}");
    assert!(
        fixture
            .directory
            .path()
            .join("rustup")
            .join("toolchains")
            .join(format!("{FIRST_CHANNEL}-{TRIPLE}"))
            .join("bin")
            .join("rustc")
            .exists(),
        "the earlier toolchain is still on the machine, for `cargo-shadow lean` to judge"
    );
    // F2: the second channel was already on the machine when this checkout's lock moved (the other worktree
    // installed it), so this run installed nothing and the record keeps naming the toolchain this tool made. The
    // line says where the install now comes from, so the state is not silent.
    assert!(
        fixture.record_of(&fixture.root).contains(FIRST_CHANNEL),
        "the record keeps naming the toolchain this tool installed: {}",
        fixture.record_of(&fixture.root)
    );
    assert!(
        moved_text.contains("this tool installed nothing for it"),
        "the run says the install was already there: {moved_text}"
    );
}

#[test]
fn an_install_another_scopes_lock_still_names_is_not_removed() {
    let fixture = Fixture::new();
    let all: [&str; 4] = [PNPM_ROW, UV_ROW, RUST_ROW, BIN_ROW];
    fixture.write_scope(&fixture.root, FIRST_CHANNEL, &all);
    fixture.write_scope(&fixture.other, FIRST_CHANNEL, &all);
    fixture.record_scope(&fixture.other);
    let first: Output = fixture.run(&fixture.root, &["install"]);
    let first_text: String = text(&first.stdout) + &text(&first.stderr);
    assert_eq!(first.status.code(), Some(0), "{first_text}");
    for id in all {
        assert!(
            fixture.record_of(&fixture.root).contains(id),
            "the install of {id} is recorded: {} {first_text}",
            fixture.record_of(&fixture.root)
        );
    }
    fixture.forget_calls();

    // Every row leaves this scope's lock, and the other checkout's lock still asks for all four installs.
    fixture.write_scope(&fixture.root, FIRST_CHANNEL, &[]);
    let left: Output = fixture.run(&fixture.root, &["install"]);
    let left_text: String = text(&left.stdout) + &text(&left.stderr);
    let removals: Vec<String> = fixture
        .calls()
        .into_iter()
        .filter(|call| {
            return call.starts_with("pnpm remove")
                || call.starts_with("uv tool uninstall")
                || call.starts_with("rustup toolchain uninstall")
                || call.starts_with("bin remove");
        })
        .collect();
    assert!(
        removals.is_empty(),
        "the other scope's lock still names every one of these installs, so none is removed: {removals:?}"
    );
    assert_eq!(left.status.code(), Some(0), "{left_text}");
    let other_lock: String = fixture.other.join(LOCK_FILE_NAME).display().to_string();
    for id in all {
        assert!(
            fixture.record_of(&fixture.root).contains(id),
            "the record keeps {id}: {}",
            fixture.record_of(&fixture.root)
        );
    }
    assert!(
        left_text.matches(&other_lock).count() == all.len(),
        "the run names the lock that still asks for each install: {left_text}"
    );

    // `list` and `prune --dry-run` read the same plan and say the same thing,
    // and the dry run takes `--lockfile` for a clone git does not list.
    let named_lock: Vec<String> = vec![
        "prune".to_string(),
        "--dry-run".to_string(),
        "--lockfile".to_string(),
        other_lock.clone(),
    ];
    let runs: [Vec<String>; 3] = [
        vec!["list".to_string()],
        vec!["prune".to_string(), "--dry-run".to_string()],
        named_lock,
    ];
    for arguments in runs {
        let borrowed: Vec<&str> = arguments.iter().map(String::as_str).collect();
        fixture.forget_calls();
        let said: Output = fixture.run(&fixture.root, &borrowed);
        let said_text: String = text(&said.stdout) + &text(&said.stderr);
        assert_eq!(said.status.code(), Some(0), "{arguments:?}: {said_text}");
        assert!(
            said_text.matches(&other_lock).count() == all.len(),
            "{arguments:?} says what install says: {said_text}"
        );
        assert!(
            !said_text.contains("would remove") && fixture.calls().is_empty(),
            "{arguments:?} removes nothing and asks no manager: {said_text} {:?}",
            fixture.calls()
        );
    }
}

#[test]
fn a_dated_nightly_whose_row_left_is_left_to_cargo_shadow_lean() {
    let fixture = Fixture::new();
    fixture.write_scope(&fixture.root, FIRST_CHANNEL, &[RUST_ROW]);
    let first: Output = fixture.run(&fixture.root, &["install"]);
    let first_text: String = text(&first.stdout) + &text(&first.stderr);
    assert_eq!(first.status.code(), Some(0), "{first_text}");
    fixture.forget_calls();
    fixture.write_scope(&fixture.root, FIRST_CHANNEL, &[]);
    let left: Output = fixture.run(&fixture.root, &["install"]);
    let left_text: String = text(&left.stdout) + &text(&left.stderr);
    assert!(
        !fixture.calls().iter().any(|call| {
            return call.starts_with("rustup toolchain uninstall");
        }),
        "a dated nightly is not this tool's to uninstall: {:?}",
        fixture.calls()
    );
    assert_eq!(left.status.code(), Some(0), "{left_text}");
    assert!(
        left_text.contains("`cargo-shadow lean`"),
        "the run says whose retirement it is: {left_text}"
    );
    assert!(
        !fixture.record_of(&fixture.root).contains(RUST_ROW),
        "the entry is forgotten: {}",
        fixture.record_of(&fixture.root)
    );
}

#[test]
fn a_rustup_toolchain_that_is_not_a_dated_nightly_leaves_with_its_row() {
    let fixture = Fixture::new();
    fixture.write_scope(&fixture.root, FIRST_CHANNEL, &[RUST_ROW]);
    let first: Output = fixture.run(&fixture.root, &["install"]);
    let first_text: String = text(&first.stdout) + &text(&first.stderr);
    assert_eq!(first.status.code(), Some(0), "{first_text}");
    // The row's channel moves to a numbered release, which `cargo-shadow lean` never retires.
    fixture.write_scope(&fixture.root, RELEASE_CHANNEL, &[RUST_ROW]);
    let installed: Output = fixture.run(&fixture.root, &["install"]);
    let installed_text: String = text(&installed.stdout) + &text(&installed.stderr);
    assert_eq!(installed.status.code(), Some(0), "{installed_text}");
    fixture.forget_calls();
    fixture.write_scope(&fixture.root, RELEASE_CHANNEL, &[]);
    let left: Output = fixture.run(&fixture.root, &["install"]);
    let left_text: String = text(&left.stdout) + &text(&left.stderr);
    assert!(
        fixture
            .calls()
            .contains(&format!("rustup toolchain uninstall {RELEASE_CHANNEL}")),
        "a release toolchain no lock names is this tool's to remove: {:?}",
        fixture.calls()
    );
    assert_eq!(left.status.code(), Some(0), "{left_text}");
}

#[test]
fn a_clones_lock_protects_a_shared_install_only_when_it_is_named() {
    let fixture = Fixture::new();
    fixture.write_scope(&fixture.root, FIRST_CHANNEL, &[PNPM_ROW]);
    let first: Output = fixture.run(&fixture.root, &["install"]);
    let first_text: String = text(&first.stdout) + &text(&first.stderr);
    assert_eq!(first.status.code(), Some(0), "{first_text}");
    // A clone git does not list keeps a lock that still asks for the package, which is not a known lock.
    let clone: PathBuf = fixture.directory.path().join("a-clone");
    fs::create_dir_all(&clone).expect("make the clone");
    let (_plan, clone_lock) = plan_and_lock(FIRST_CHANNEL, &[PNPM_ROW], false);
    let named_lock: PathBuf = clone.join(LOCK_FILE_NAME);
    fs::write(&named_lock, clone_lock).expect("write the clone's lock");
    fixture.write_scope(&fixture.root, FIRST_CHANNEL, &[]);
    let named: String = named_lock.display().to_string();

    // The dry run that names the clone's lock says the install stays, and names the file that asked for it.
    fixture.forget_calls();
    let kept: Output = fixture.run(
        &fixture.root,
        &["prune", "--dry-run", "--lockfile", named.as_str()],
    );
    let kept_text: String = text(&kept.stdout) + &text(&kept.stderr);
    assert_eq!(kept.status.code(), Some(0), "{kept_text}");
    assert!(
        kept_text.contains(&named) && !kept_text.contains("would remove"),
        "a named lock keeps the install and the sentence names it: {kept_text}"
    );

    // Without the name, the same lock protects nothing and the same dry run names the removal.
    let unnamed: Output = fixture.run(&fixture.root, &["prune", "--dry-run"]);
    let unnamed_text: String = text(&unnamed.stdout) + &text(&unnamed.stderr);
    assert_eq!(unnamed.status.code(), Some(0), "{unnamed_text}");
    assert!(
        unnamed_text.contains("would remove the pnpm package wrangler"),
        "a clone git does not list is not a known lock: {unnamed_text}"
    );
}

#[test]
fn a_row_moved_to_another_route_whose_install_fails_keeps_the_install_it_had() {
    // H1's route case through the built binary: the row moves from `uv` to `pnpm`, pnpm refuses the install,
    // and the uv tool it had is still the row's only install.
    let fixture = Fixture::new();
    fixture.write_scope(&fixture.root, FIRST_CHANNEL, &[UV_ROW]);
    let first: Output = fixture.run(&fixture.root, &["install"]);
    let first_text: String = text(&first.stdout) + &text(&first.stderr);
    assert_eq!(first.status.code(), Some(0), "{first_text}");
    assert!(
        fixture
            .record_of(&fixture.root)
            .contains("\"manager\": \"uv\""),
        "the uv install is recorded: {}",
        fixture.record_of(&fixture.root)
    );
    fixture.forget_calls();

    fs::write(fixture.state.join("pnpm-refuses"), "").expect("make pnpm refuse its installs");
    fixture.write_scope_by(&fixture.root, FIRST_CHANNEL, &[UV_ROW], true);
    let moved: Output = fixture.run(&fixture.root, &["install"]);
    let moved_text: String = text(&moved.stdout) + &text(&moved.stderr);
    assert_eq!(
        moved.status.code(),
        Some(1),
        "the refused install fails the run: {moved_text}"
    );
    assert!(
        !fixture
            .calls()
            .iter()
            .any(|call| return call.starts_with("uv tool uninstall")),
        "the install the row had is not removed while its new one is missing: {:?}",
        fixture.calls()
    );
    assert!(
        fixture
            .record_of(&fixture.root)
            .contains("\"manager\": \"uv\""),
        "the record still names the install that is there: {}",
        fixture.record_of(&fixture.root)
    );

    // The pnpm install lands on the next run, and only then does the uv tool leave.
    fs::remove_file(fixture.state.join("pnpm-refuses")).expect("let pnpm install again");
    fixture.forget_calls();
    let replaced: Output = fixture.run(&fixture.root, &["install"]);
    let replaced_text: String = text(&replaced.stdout) + &text(&replaced.stderr);
    assert_eq!(replaced.status.code(), Some(0), "{replaced_text}");
    assert!(
        fixture
            .calls()
            .iter()
            .any(|call| return call == "uv tool uninstall slopo"),
        "the install the row replaced is removed once the new one is made: {:?}",
        fixture.calls()
    );
    let record: String = fixture.record_of(&fixture.root);
    assert!(
        record.contains("\"manager\": \"pnpm\"") && !record.contains("\"manager\": \"uv\""),
        "the record names the install the row asks for now and nothing it replaced: {record}"
    );
}

//region F1: a night whose installs all succeeded does not fail on a lock it could not read

#[test]
fn a_known_lock_that_cannot_be_read_leaves_the_install_and_exits_zero() {
    // F1: `npm:wrangler` is installed and recorded, the checkout's lock drops its row, and the other worktree's
    // lock is in the middle of a merge. Before this, `install`, `list` and `prune` all exited 1 and the
    // daily update's repository group could not land anything until a person repaired that worktree.
    let fixture = Fixture::new();
    fixture.write_scope(&fixture.root, FIRST_CHANNEL, &[PNPM_ROW]);
    fixture.write_scope(&fixture.other, FIRST_CHANNEL, &[PNPM_ROW]);
    fixture.record_scope(&fixture.other);
    let first: Output = fixture.run(&fixture.root, &["install"]);
    let first_text: String = text(&first.stdout) + &text(&first.stderr);
    assert_eq!(first.status.code(), Some(0), "{first_text}");
    assert!(
        fixture.record_of(&fixture.root).contains(PNPM_ROW),
        "the install of the row is recorded: {} {first_text}",
        fixture.record_of(&fixture.root)
    );
    // The row leaves this checkout's lock, so its recorded install is stale and the run has to read the other
    // worktree's lock to judge it. That lock is in the middle of a merge.
    fixture.write_scope(&fixture.root, FIRST_CHANNEL, &[]);
    let conflicted: &str = "<<<<<<< HEAD\n{\"schemaVersion\":1,\"tools\":{}}\n=======\n{\"schemaVersion\":1,\"tools\":{}}\n>>>>>>> origin/main\n";
    fs::write(fixture.other.join(LOCK_FILE_NAME), conflicted).expect("write the conflicted lock");
    fixture.forget_calls();

    let installed: Output = fixture.run(&fixture.root, &["install"]);
    let installed_text: String = text(&installed.stdout) + &text(&installed.stderr);
    assert_eq!(
        installed.status.code(),
        Some(0),
        "a night whose installs all succeeded does not fail on a lock it could not read: {installed_text}"
    );
    assert!(
        installed_text.contains("is not JSON")
            && installed_text.contains(&fixture.other.join(LOCK_FILE_NAME).display().to_string())
            && installed_text.contains("nothing it might still ask for is removed"),
        "the line names the lock and what kept the install: {installed_text}"
    );
    assert!(
        !fixture
            .calls()
            .iter()
            .any(|call| return call.starts_with("pnpm remove")),
        "nothing is removed: {:?}",
        fixture.calls()
    );
    assert!(
        fixture.record_of(&fixture.root).contains(PNPM_ROW),
        "the install nobody proved unwanted stays: {}",
        fixture.record_of(&fixture.root)
    );

    let listed: Output = fixture.run(&fixture.root, &["list"]);
    let listed_text: String = text(&listed.stdout) + &text(&listed.stderr);
    assert_eq!(listed.status.code(), Some(0), "{listed_text}");
    assert!(listed_text.contains("is not JSON"), "{listed_text}");

    let pruned: Output = fixture.run(&fixture.root, &["prune", "--dry-run"]);
    let pruned_text: String = text(&pruned.stdout) + &text(&pruned.stderr);
    assert_eq!(pruned.status.code(), Some(0), "{pruned_text}");
    assert!(pruned_text.contains("is not JSON"), "{pruned_text}");

    // What: the same three verbs once the worktree's lock is readable again.
    // Why: the control above would also pass if nothing were ever removed, and the point is that the removal
    //  happens as soon as the lock can say whether it wants the install.
    fs::write(
        fixture.other.join(LOCK_FILE_NAME),
        fs::read(fixture.root.join(LOCK_FILE_NAME)).expect("the checkout's lock"),
    )
    .expect("write a readable lock");
    fixture.forget_calls();
    let after: Output = fixture.run(&fixture.root, &["install"]);
    let after_text: String = text(&after.stdout) + &text(&after.stderr);
    assert_eq!(after.status.code(), Some(0), "{after_text}");
    assert!(
        fixture
            .calls()
            .iter()
            .any(|call| return call == "pnpm remove --global wrangler"),
        "the install leaves once no lock names it and every lock can be read: {:?}",
        fixture.calls()
    );
}

#[test]
fn a_recorded_folder_whose_disk_is_away_keeps_the_install_and_names_its_lock() {
    // A folder whose parent is away, which is what an unmounted disk leaves, keeps the lock its entry recorded.
    let fixture = Fixture::new();
    fixture.write_scope(&fixture.root, FIRST_CHANNEL, &[PNPM_ROW]);
    fixture.write_scope(&fixture.other, FIRST_CHANNEL, &[PNPM_ROW]);
    fixture.record_scope(&fixture.other);
    let first: Output = fixture.run(&fixture.root, &["install"]);
    let first_text: String = text(&first.stdout) + &text(&first.stderr);
    assert_eq!(first.status.code(), Some(0), "{first_text}");
    fixture.write_scope(&fixture.root, FIRST_CHANNEL, &[]);
    let away: PathBuf = fixture.directory.path().join("the-disk-away");
    fs::rename(fixture.directory.path().join("disk"), &away).expect("move the disk away");
    fixture.forget_calls();

    let installed: Output = fixture.run(&fixture.root, &["install"]);
    let installed_text: String = text(&installed.stdout) + &text(&installed.stderr);
    assert_eq!(
        installed.status.code(),
        Some(0),
        "a lock behind a missing disk holds the removal and does not fail the run: {installed_text}"
    );
    assert!(
        installed_text.contains(&fixture.other.join(LOCK_FILE_NAME).display().to_string())
            && installed_text.contains("still names it")
            && !installed_text.contains("--lockfile"),
        "the line names the lock that keeps the install and names no option `install` does not take: \
         {installed_text}"
    );
    assert!(
        fixture.record_of(&fixture.root).contains(PNPM_ROW),
        "the install stays: {}",
        fixture.record_of(&fixture.root)
    );
}

//endregion

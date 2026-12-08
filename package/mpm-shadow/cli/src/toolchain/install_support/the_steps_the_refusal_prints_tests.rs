//! What:
//! The controls that every step the refusal of a platform with no artifact row prints is a step carried out here,
//! on a fixture plan and a fixture lock,
//! with the run after it not refusing;
//! and that the two edits it says do not end the refusal really do not.
//! Why:
//! The sentence that refusal prints has been worded three times from reading the code,
//! and each read found steps that do not work
//! (`doc/second-pass-read-of-0.2.7-alpha.42-of-2026-12-07.md`,
//! M-1,
//! M-2,
//! M-3,
//! L-1 and L-2):
//! a program placed by its own installer is never seen by a later `install`,
//! a new entry added beside the refused one leaves the refused one refusing,
//! a `cargo:` request for one of this repository's own crates never compiles,
//! and an `options.asset` glob was said to be no help where it is the only edit that settles some states.
//! A step this file cannot carry out is a step the sentence may not offer,
//! so each control below runs the step a person would run and then reads what the run after it answers.
//! The network is the `HttpGet` seam with the crate's own `FakeHttp`,
//! because a program built in a worktree on this machine cannot reach github.com
//! and a step that needed the real GitHub would prove nothing about a printed step;
//! the two seams record every URL and every program they were asked for,
//! so a control also proves that nothing reached the host or the network.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // toolchain/install-support/the-steps-the-refusal-prints.test.ts
//! const fixture = Fixture.repo(PLAN, LOCK, 'linux-x64-musl');
//! const refusal = artifactForHost(fixture.scope.kind, fixture.tool(), 'linux-x64-musl');
//! fixture.serveGnuOnlyReleaseThenAMuslPinnedRelease();
//! fixture.writePlanRequest('v1.1.0');
//! expect(fixture.updateNamed().outcomes).toEqual([{ kind: 'moved', ... }]);
//! expect(fixture.install().failed).toEqual([]);
//! expect(fixture.muslRow()).toBeDefined();
//! ```

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use crate::a_path_in_a_printed_line::shown_in_a_sentence;

use super::super::context::{
    Context,
    Host,
};
use super::super::error::ToolchainError;
use super::super::fakes::{
    FakeHttp,
    FakeRunner,
};
use super::super::fakes_cargo::fake_binstall;
use super::super::install_argument::{
    add_named_tools,
    nothing_stops_the_run,
};
use super::super::install_support::artifact_for_host;
use super::super::lock::{
    Lock,
    ParsedLock,
    parse_lock,
    render_lock,
};
use super::super::model::{
    LockedTool,
    OsFamily,
};
use super::super::observe::observe_tool;
use super::super::runner::RunRequest;
use super::super::scope::{
    EnvMap,
    Scope,
    ScopeKind,
    repo_scope,
};
use super::super::sync::{
    LockPolicy,
    SyncReport,
    run_sync_with,
};
use super::super::update::{
    UpdateReport,
    run_update_for,
};
use super::super::lock::parse_lock as read_the_lock;

/// The tool the fixture's plan declares.
const TOOL_ID: &str = "github:example/tool";

/// The program that tool declares,
/// which is the name a release archive must hold.
const TOOL_BIN: &str = "tool";

/// The repository the fixture's request names.
const TOOL_REPO: &str = "example/tool";

/// The program the `cargo:` request of the plan-edit control declares.
const CARGO_BIN: &str = "fd";

/// The crate that control names.
const CARGO_CRATE: &str = "fd-find";

/// The crate's version,
/// which the edited request pins.
const CARGO_VERSION: &str = "10.4.2";

/// The platform a control pretends the machine is,
/// for the arm where the lock records the platform and the release names no `musl` build.
const MUSL_PLATFORM: &str = "linux-x64-musl";

/// The platform a control pretends the machine is,
/// for the arm where a glob of the person's own left the row out.
const GLOB_PLATFORM: &str = "linux-arm64";

/// What:
/// One throwaway account:
/// a worktree with its own plan and lock,
/// a fake home,
/// a recording runner,
/// a table-driven network,
/// and the machine a control pretends this is.
/// Why:
/// Each control writes one state into these files and then runs the step the refusal printed;
/// nothing here reads or writes the real `~/.config`,
/// `~/.local` or `~/.cargo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Fixture { scope: Scope; env: EnvMap; runner: FakeRunner; http: FakeHttp; host: Host; }
/// ```
struct Fixture {
    /// Keeps the disposable directory alive until the fixture drops.
    _directory: tempfile::TempDir,
    /// The worktree's scope,
    /// whose plan and lock a control writes.
    scope: Scope,
    /// The environment every run is given.
    env: EnvMap,
    /// The recording stand-in for every program.
    runner: FakeRunner,
    /// The table-driven stand-in for every URL.
    http: FakeHttp,
    /// The machine the run is told it is.
    host: Host,
}

/// The methods of `Fixture`.
impl Fixture {
    /// What:
    /// A worktree whose plan and lock hold the text given,
    /// on a machine whose platform is `platform`.
    /// Why:
    /// The state the refusal is for is one pair of files,
    /// so one constructor takes them and every control starts by naming its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Fixture.repo(planText: string, lockText: string, platform: string): Fixture
    /// ```
    fn repo(
        plan_text: &str,
        lock_text: &str,
        platform: &str,
    ) -> Fixture {
        let directory: tempfile::TempDir = crate::test_scratch::scratch();
        let home: PathBuf = directory.path().join("home");
        let root: PathBuf = directory.path().join("work");
        fs::create_dir_all(&home).expect("make the home");
        fs::create_dir_all(&root).expect("make the worktree");
        let env: EnvMap = EnvMap::from_pairs(&[("HOME", home.to_str().expect("utf-8"))]);
        let scope: Scope = repo_scope(&root, &env).expect("the worktree's scope");
        fs::write(&scope.plan_file, plan_text).expect("write the plan");
        let parsed: ParsedLock = parse_lock(ScopeKind::Repo, lock_text, "the fixture's lock")
            .expect("the fixture's lock parses");
        fs::write(&scope.lock_file, render_lock(&parsed.lock)).expect("write the lock");
        return Fixture {
            _directory: directory,
            scope,
            env,
            runner: FakeRunner::new(),
            http: FakeHttp::new(),
            host: Host {
                platform: platform.to_string(),
                family: Some(OsFamily::Linux),
                rustup_host: std::cell::RefCell::new(None),
            },
        };
    }

    /// The context the installers and resolvers of this run are handed.
    fn context<'a>(
        &'a self,
        tools: &'a [LockedTool],
    ) -> Context<'a> {
        return Context {
            scope: &self.scope,
            env: &self.env,
            runner: &self.runner,
            http: &self.http,
            host: &self.host,
            tools,
        };
    }

    /// What:
    /// The lock as the file on disk holds it.
    /// Why:
    /// A control reads back what a step wrote,
    /// and the file is what a person would open.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixture.lock(): Lock
    /// ```
    fn lock(&self) -> Lock {
        let text: String = fs::read_to_string(&self.scope.lock_file).expect("read the lock");
        return read_the_lock(ScopeKind::Repo, &text, "the fixture's lock")
            .expect("the lock the step wrote parses")
            .lock;
    }

    /// The one tool of the lock on disk.
    fn tool(&self) -> LockedTool {
        let tool: LockedTool = self
            .lock()
            .tools
            .first()
            .expect("the lock holds one tool")
            .clone();
        return tool;
    }

    /// Writes a plan text over the fixture's plan.
    fn write_plan(
        &self,
        plan_text: &str,
    ) {
        fs::write(&self.scope.plan_file, plan_text).expect("write the plan");
    }

    /// What:
    /// The refusal the fixture's lock prints for `platform`.
    /// Why:
    /// Every control starts from the sentence a person meets,
    /// so no control can assert a step the sentence does not print.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixture.refusal(platform): string
    /// ```
    fn refusal(
        &self,
        platform: &str,
    ) -> String {
        let tool: LockedTool = self.tool();
        let error: ToolchainError = artifact_for_host(&self.scope, &tool, platform)
            .expect_err("the lock holds no row for this platform");
        return error.text();
    }

    /// Runs the named `update` a printed step names.
    fn update_named(
        &self,
        id: &str,
    ) -> UpdateReport {
        return run_update_for(
            &self.scope,
            &self.env,
            &self.runner,
            &self.http,
            &self.host,
            false,
            &[id.to_string()],
        )
        .expect("the named update answers");
    }

    /// Runs `install`,
    /// as the sentence's install step does.
    fn install(&self) -> SyncReport {
        return run_sync_with(
            &self.scope,
            &self.env,
            &self.runner,
            &self.http,
            &self.host,
            LockPolicy::Resolve,
        )
        .expect("the install answers");
    }

    /// The text of the row the lock holds for `platform`,
    /// or `None`.
    fn row_url(
        &self,
        platform: &str,
    ) -> Option<String> {
        for (key, artifact) in &self.tool().artifacts {
            if key == platform {
                return Some(artifact.url.clone());
            }
        }
        return None;
    }
}

/// What:
/// One asset of a stand-in release:
/// the name GitHub lists and the body a download answers with.
/// Why:
/// The chooser reads the names and the install reads the bodies,
/// so a release a control stages is that pair and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Asset = { name: string; body: string };
/// ```
struct Asset {
    /// The file name the release lists.
    name: &'static str,
    /// What a download of it answers with.
    body: &'static str,
}

/// The URL GitHub lists an asset of `repo` at,
/// for `tag`.
fn asset_url(
    tag: &str,
    name: &str,
) -> String {
    return format!("https://github.com/{TOOL_REPO}/releases/download/{tag}/{name}");
}

/// What:
/// A release document of the fixture's repository,
/// with these asset names,
/// and no `digest` field.
/// Why:
/// With no digest the update hashes the download itself,
/// which is the digest the install then verifies against,
/// so a control cannot stage a lock row whose bytes are not what the network answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function releaseJson(tag: string, assets: Asset[]): string
/// ```
fn release_json(
    tag: &str,
    assets: &[Asset],
) -> String {
    let mut listed: Vec<String> = Vec::new();
    for asset in assets {
        listed.push(format!(
            "{{\"name\": \"{}\", \"browser_download_url\": \"{}\"}}",
            asset.name,
            asset_url(tag, asset.name)
        ));
    }
    return format!(
        "{{\"tag_name\": \"{tag}\", \"assets\": [{}]}}",
        listed.join(", ")
    );
}

/// What:
/// Stages `tag` on the fixture's network,
/// with its release document at the tag URL,
/// at the latest URL when it is the newest,
/// and every asset's body at the URL the document names.
/// Why:
/// A lookup that a control did not stage answers 404,
/// so a control proves by its own success that it staged every request the step makes;
/// a request that names a range is looked up at `releases/latest` and only falls back to the tag URL when the request
/// names one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fixture.serveRelease(tag: string, assets: Asset[], newest = false): void
/// ```
fn serve_release(
    fixture: &Fixture,
    tag: &str,
    assets: &[Asset],
    newest: bool,
) {
    for asset in assets {
        fixture
            .http
            .serve(&asset_url(tag, asset.name), asset.body.as_bytes());
    }
    let document: String = release_json(tag, assets);
    fixture.http.serve(
        &format!("https://api.github.com/repos/{TOOL_REPO}/releases/tags/{tag}"),
        document.as_bytes(),
    );
    if newest {
        fixture.http.serve(
            &format!("https://api.github.com/repos/{TOOL_REPO}/releases/latest"),
            document.as_bytes(),
        );
    }
}

/// Stops the `gh auth token` question the resolver asks,
/// so the recorded program lines hold the install and nothing else.
fn no_github_token(fixture: &Fixture) {
    fixture.runner.fail("gh auth token", "no gh here");
}

/// What:
/// The effect of a `tar --extract` of a release archive that holds this program.
/// Why:
/// The install unpacks through the runner,
/// so a stand-in has to leave the program a real `tar` would,
/// or the install reads its own copy as empty and fails.
///
/// In TS you'd write (pseudocode):
///
/// ```ts
/// fixture.runner.on('tar --extract', (request) => writeExecutable(join(directory(request), BIN)));
/// ```
fn tar_unpacks_the_program(fixture: &Fixture) {
    fixture.runner.on(
        "tar --extract",
        Box::new(|request: &RunRequest| {
            let position: usize = request
                .args
                .iter()
                .position(|argument| return argument == "--directory")
                .expect("a directory");
            let directory: PathBuf = PathBuf::from(&request.args[position + 1]);
            super::super::fakes::write_executable(&directory.join(TOOL_BIN));
        }),
    );
}

/// The plan text of a fixture whose one entry is an archive of the fixture's repository,
/// with `request` as its request and these options.
fn plan_with(
    request: &str,
    options: &str,
) -> String {
    return format!(
        "{{\n  \"schemaVersion\": 1,\n  \"tools\": {{\n    \"{TOOL_ID}\": {{\n      \"request\": \"{request}\",\n      \"route\": \"archive\",\n      \"bins\": [\"{TOOL_BIN}\"],\n      \"options\": {options}\n    }}\n  }}\n}}\n"
    );
}

/// One lock row of the fixture's tool,
/// at `request` and `version`,
/// with one artifact for each platform named,
/// all at the body that platform's asset holds.
fn lock_text_of(
    request: &str,
    version: &str,
    rows: &[(&str, &str)],
) -> String {
    let mut artifacts: Vec<String> = Vec::new();
    for (platform, url) in rows {
        artifacts.push(format!(
            "\"{platform}\":{{\"url\":\"{url}\",\"sha256\":\"{sha}\"}}",
            sha = crate::toolchain::hash::sha256_hex(url.as_bytes())
        ));
    }
    return format!(
        "{{\"schemaVersion\":1,\"tools\":{{\"{TOOL_ID}\":{{\"request\":\"{request}\",\"version\":\"{version}\",\"route\":\"archive\",\"bins\":[\"{TOOL_BIN}\"],\"env\":{{}},\"options\":{{}},\"artifacts\":{{{}}}}}}}}}",
        artifacts.join(",")
    );
}

//region the version step

/// What:
/// The release assets of the state the version step is for:
/// the newest release names `gnu` builds for both CPUs and no `musl` build,
/// and an older tag names a `musl` build for both.
/// Why:
/// A request that names a range is resolved to the newest release,
/// which gives this platform no row,
/// so the only step that settles the state is naming the older tag that carries one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEWEST: Asset[] = [{ name: 'tool-1.2.0-x86_64-unknown-linux-gnu.tar.gz', body: 'gnu x64' }, ...];
/// const OLDER: Asset[] = [{ name: 'tool-1.1.0-x86_64-unknown-linux-musl.tar.gz', body: 'musl x64' }, ...];
/// ```
const NEWEST_RELEASE: [Asset; 4] = [
    Asset {
        name: "tool-1.2.0-x86_64-unknown-linux-gnu.tar.gz",
        body: "the newest release's x86_64 glibc build",
    },
    Asset {
        name: "tool-1.2.0-aarch64-unknown-linux-gnu.tar.gz",
        body: "the newest release's aarch64 glibc build",
    },
    Asset {
        name: "tool-1.2.0-x86_64-apple-darwin.tar.gz",
        body: "the newest release's apple build",
    },
    Asset {
        name: "tool-1.2.0-aarch64-apple-darwin.tar.gz",
        body: "the newest release's apple build",
    },
];

/// The older tag's assets,
/// which carry a `musl` build for both CPUs.
const OLDER_RELEASE: [Asset; 4] = [
    Asset {
        name: "tool-1.1.0-x86_64-unknown-linux-gnu.tar.gz",
        body: "the older release's x86_64 glibc build",
    },
    Asset {
        name: "tool-1.1.0-x86_64-unknown-linux-musl.tar.gz",
        body: "the older release's x86_64 musl build",
    },
    Asset {
        name: "tool-1.1.0-aarch64-unknown-linux-gnu.tar.gz",
        body: "the older release's aarch64 glibc build",
    },
    Asset {
        name: "tool-1.1.0-aarch64-unknown-linux-musl.tar.gz",
        body: "the older release's aarch64 musl build",
    },
];

/// The tag of the release that carries the `musl` build.
const OLDER_TAG: &str = "v1.1.0";

/// What:
/// The fixture of a lock resolved from a floating request before the release named a `musl` build:
/// both `gnu` rows,
/// no `musl` row,
/// and the newest release still naming none.
/// Why:
/// That is the state the version step is for,
/// and `update <id>` alone cannot settle it,
/// which the control below shows before it carries the step out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = Fixture.repo(planWith('github:example/tool@latest', '{}'), lockTextOf('github:example/tool@latest', '1.2.0', gnuRows), 'linux-x64-musl');
/// ```
fn fixture_of_the_version_step() -> Fixture {
    let plan: String = plan_with(&format!("{TOOL_ID}@latest"), "{}");
    let lock: String = lock_text_of(
        &format!("{TOOL_ID}@latest"),
        "1.2.0",
        &[
            (
                "linux-arm64",
                &asset_url("v1.2.0", "tool-1.2.0-aarch64-unknown-linux-gnu.tar.gz"),
            ),
            (
                "linux-x64",
                &asset_url("v1.2.0", "tool-1.2.0-x86_64-unknown-linux-gnu.tar.gz"),
            ),
        ],
    );
    let fixture: Fixture = Fixture::repo(&plan, &lock, MUSL_PLATFORM);
    no_github_token(&fixture);
    serve_release(&fixture, "v1.2.0", &NEWEST_RELEASE, true);
    serve_release(&fixture, OLDER_TAG, &OLDER_RELEASE, false);
    tar_unpacks_the_program(&fixture);
    return fixture;
}

#[test]
fn the_version_step_it_prints_gives_the_platform_its_row_and_the_install_after_it_does_not_refuse() {
    let fixture: Fixture = fixture_of_the_version_step();
    let printed: String = fixture.refusal(MUSL_PLATFORM);
    // What: the plan file the step edits, which a person has to open by its own path.
    // Why: the file is one of the two the state is made of, and a step that named only "the plan" left the
    //  machine-wide scope's file to be guessed (L-2).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(printed).toContain(`in \`${shownInASentence(fixture.scope.planFile)}\``);
    // ```
    assert!(
        printed.contains(&shown_in_a_sentence(&fixture.scope.plan_file)),
        "the version step names the plan file it edits: {printed}"
    );
    // What: the tag rule, which is how a person finds the release to name.
    // Why: a request other than `latest` is looked up as a tag, as written or with a `v`, and nothing else said so.
    assert!(
        printed.contains("as its tag is written or with a leading `v`"),
        "the version step says which version to write: {printed}"
    );
    // What: the two commands the step tells a person to run, in the scope of this run.
    // Why: the install was left as the words "install again" with no command and so no scope word (L-2).
    assert!(
        printed.contains(&format!(
            "`mpm-shadow update {TOOL_ID}` and then `mpm-shadow install`"
        )),
        "the version step prints the update and the install of a checkout's run: {printed}"
    );
    // What: how far the edit reaches, which the sentence used to leave unsaid.
    // Why: the plan is shared by every machine that reads it, so a person pinning one platform pins them all.
    assert!(
        printed.contains("pins every platform that reads the plan"),
        "the version step says the edit pins every platform: {printed}"
    );
    // What: `update <id>` alone, run first, so the control shows the version step is the step this state needs.
    // Why: a floating request is re-resolved, and the release names no `musl` build, so that run gives no row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fixture.updateNamed(TOOL_ID);
    // expect(fixture.rowUrl('linux-x64-musl')).toBeUndefined();
    // ```
    fixture.update_named(TOOL_ID);
    assert_eq!(
        fixture.row_url(MUSL_PLATFORM),
        None,
        "a plain named update of a release that names no musl build gives this platform no row"
    );
    // What: the step, carried out the way a person carries it out: the version written into the entry's request.
    // Why: the sentence says to write the version into the plan's request for this tool, so that is the edit made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fixture.writePlan(planWith(`github:example/tool@${OLDER_TAG}`, '{}'));
    // fixture.updateNamed(TOOL_ID);
    // ```
    fixture.write_plan(&plan_with(&format!("{TOOL_ID}@{OLDER_TAG}"), "{}"));
    fixture.update_named(TOOL_ID);
    let row: Option<String> = fixture.row_url(MUSL_PLATFORM);
    assert_eq!(
        row.as_deref(),
        Some(
            asset_url(OLDER_TAG, "tool-1.1.0-x86_64-unknown-linux-musl.tar.gz").as_str()
        ),
        "the release the step names gives this platform its row"
    );
    // What: the install the sentence prints, run after the update it prints.
    // Why: the bar is that the run after the step does not refuse, and an install that still refused would mean the
    //  step settles the lock and not the machine.
    let report: SyncReport = fixture.install();
    assert!(
        report.failed.is_empty(),
        "the install after the step does not refuse: {:?}",
        report.failed
    );
    assert!(
        report
            .installed
            .iter()
            .any(|id| return id == TOOL_ID),
        "the install after the step places the tool: {:?}",
        report.installed
    );
    let tools: Vec<LockedTool> = fixture.lock().tools;
    let context: Context = fixture.context(&tools);
    let observed: Option<String> = observe_tool(&context, &tools[0])
        .expect("the observation answers");
    assert_eq!(
        observed.as_deref(),
        Some("1.1.0"),
        "the tool is installed at the version the step named"
    );
}

//endregion

//region the update that needs no plan edit

/// The newest release of the state where a release gained a `musl` build after the lock was written.
const MUSL_GAINED_RELEASE: [Asset; 4] = [
    Asset {
        name: "tool-1.2.0-x86_64-unknown-linux-gnu.tar.gz",
        body: "the newest release's x86_64 glibc build",
    },
    Asset {
        name: "tool-1.2.0-x86_64-unknown-linux-musl.tar.gz",
        body: "the x86_64 musl build this release gained",
    },
    Asset {
        name: "tool-1.2.0-aarch64-unknown-linux-gnu.tar.gz",
        body: "the newest release's aarch64 glibc build",
    },
    Asset {
        name: "tool-1.2.0-aarch64-unknown-linux-musl.tar.gz",
        body: "the aarch64 musl build this release gained",
    },
];

#[test]
fn the_named_update_it_prints_with_no_plan_edit_gives_the_platform_its_row() {
    let plan: String = plan_with(&format!("{TOOL_ID}@latest"), "{}");
    let lock: String = lock_text_of(
        &format!("{TOOL_ID}@latest"),
        "1.2.0",
        &[
            (
                "linux-arm64",
                &asset_url("v1.2.0", "tool-1.2.0-aarch64-unknown-linux-gnu.tar.gz"),
            ),
            (
                "linux-x64",
                &asset_url("v1.2.0", "tool-1.2.0-x86_64-unknown-linux-gnu.tar.gz"),
            ),
        ],
    );
    let fixture: Fixture = Fixture::repo(&plan, &lock, MUSL_PLATFORM);
    no_github_token(&fixture);
    serve_release(&fixture, "v1.2.0", &MUSL_GAINED_RELEASE, true);
    tar_unpacks_the_program(&fixture);
    let printed: String = fixture.refusal(MUSL_PLATFORM);
    // What: the step that needs no edit at all, in the words the sentence prints it.
    // Why: the sentence named no `update` for a floating request, and the version step was heavier than the state
    //  needs (L-1).
    assert!(
        printed.contains(&format!(
            "`mpm-shadow update {TOOL_ID}` alone, with no plan edit"
        )),
        "the refusal names the named update that needs no plan edit: {printed}"
    );
    // What: the step itself, with the plan untouched.
    // Why: that is the whole claim: the edit is not needed for a request that names a range.
    fixture.update_named(TOOL_ID);
    assert_eq!(
        fixture.row_url(MUSL_PLATFORM).as_deref(),
        Some(
            asset_url("v1.2.0", "tool-1.2.0-x86_64-unknown-linux-musl.tar.gz").as_str()
        ),
        "the named update alone gives the platform the row the release gained"
    );
    let report: SyncReport = fixture.install();
    assert!(
        report.failed.is_empty(),
        "the install after the named update does not refuse: {:?}",
        report.failed
    );
}

//endregion

//region the plan edits that do end the refusal

/// What:
/// The plan of the state where the person removes the refused entry.
/// Why:
/// A tool the plan no longer declares is a difference `install` writes into the lock itself,
/// so the run after the edit has nothing to install and nothing to refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMPTY_PLAN = '{"schemaVersion": 1, "tools": {}}';
/// ```
const EMPTY_PLAN: &str = "{\n  \"schemaVersion\": 1,\n  \"tools\": {}\n}\n";

#[test]
fn deleting_the_entry_from_the_plan_ends_the_refusal_and_the_install_after_it_writes_the_lock() {
    let plan: String = plan_with(&format!("{TOOL_ID}@latest"), "{}");
    let lock: String = lock_text_of(
        &format!("{TOOL_ID}@latest"),
        "1.2.0",
        &[("linux-x64", &asset_url("v1.2.0", "tool-1.2.0-x86_64-unknown-linux-gnu.tar.gz"))],
    );
    let fixture: Fixture = Fixture::repo(&plan, &lock, MUSL_PLATFORM);
    no_github_token(&fixture);
    let printed: String = fixture.refusal(MUSL_PLATFORM);
    assert!(
        printed.contains(&format!(
            "Deleting this entry from that file ends it too"
        )) && printed.contains(&shown_in_a_sentence(&fixture.scope.plan_file)),
        "the refusal names deleting the entry as a step that ends it: {printed}"
    );
    // What: the step, carried out: the entry is gone from the plan before the install runs.
    // Why: a plan tool the lock lacks needs a resolve, and a lock tool the plan no longer declares is the projection
    //  an install writes offline, so this is the edit that removes the refusal rather than moving it.
    fixture.write_plan(EMPTY_PLAN);
    let report: SyncReport = fixture.install();
    assert!(
        report.failed.is_empty(),
        "the install after the entry was deleted does not refuse: {:?}",
        report.failed
    );
    assert!(
        fixture.lock().tools.is_empty(),
        "the install wrote the lock the edited plan asks for"
    );
}

#[test]
fn setting_the_entrys_request_and_route_together_ends_the_refusal_and_the_install_after_it_installs() {
    let plan: String = plan_with(&format!("{TOOL_ID}@latest"), "{}");
    let lock: String = lock_text_of(
        &format!("{TOOL_ID}@latest"),
        "1.2.0",
        &[("linux-x64", &asset_url("v1.2.0", "tool-1.2.0-x86_64-unknown-linux-gnu.tar.gz"))],
    );
    let fixture: Fixture = Fixture::repo(&plan, &lock, MUSL_PLATFORM);
    no_github_token(&fixture);
    fixture
        .runner
        .on("cargo binstall", fake_binstall(&[CARGO_BIN]));
    let printed: String = fixture.refusal(MUSL_PLATFORM);
    // What: the entry, its request and its route, named as the three things the edit changes.
    // Why: a plan entry holds `request` and `route` as two fields and nothing pairs them, so an entry whose request
    //  moved alone is refused by the archive route it still names (M-2's second part).
    assert!(
        printed.contains("set its `request` and its `route` together"),
        "the refusal names the two fields the edit sets together: {printed}"
    );
    // What: the third field the same entry needs, which is the programs the request's package holds.
    // Why: an entry whose bins still name the old programs installs a tool nothing exposes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(printed).toContain("and its `bins` to the programs that request's package holds");
    // ```
    assert!(
        printed.contains("and its `bins` to the programs that request's package holds"),
        "the refusal names the bins the edit sets with the other two: {printed}"
    );
    assert!(
        printed.contains("`cargo:<crate>@<version>` with `cargo-binstall`"),
        "the refusal shows the edit with a request and the route that reads it: {printed}"
    );
    // What: the step, carried out on the same entry, both fields in one edit.
    // Why: a control that edited only one of them is the state `install <request>` leaves, and that one refreshes
    //  nothing.
    fixture.write_plan(&format!(
        "{{\n  \"schemaVersion\": 1,\n  \"tools\": {{\n    \"{TOOL_ID}\": {{\n      \"request\": \"cargo:{CARGO_CRATE}@{CARGO_VERSION}\",\n      \"route\": \"cargo-binstall\",\n      \"bins\": [\"{CARGO_BIN}\"]\n    }}\n  }}\n}}\n"
    ));
    let report: SyncReport = fixture.install();
    assert!(
        report.failed.is_empty(),
        "the install after the edit does not refuse: {:?}",
        report.failed
    );
    assert!(
        report
            .installed
            .iter()
            .any(|id| return id == TOOL_ID),
        "the install after the edit places the tool the entry now names: {:?}",
        report.installed
    );
    assert!(
        fixture
            .runner
            .lines()
            .iter()
            .any(|line| return line.starts_with("cargo binstall")),
        "the route the edit named is the one that ran: {:?}",
        fixture.runner.lines()
    );
    // What: the program the entry's `bins` name is the one the install exposes.
    // Why: that is what the third field of the edit is for, and an entry whose bins still named the old program would
    //  pass the two assertions above with nothing to run on the machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(findBinOf(theTool, 'fd', fixture.scope, fixture.env, [], undefined)).toBeDefined();
    // ```
    let installed: LockedTool = fixture.tool();
    let exposed: Option<PathBuf> = super::super::layout::find_tool_bin(
        &installed,
        CARGO_BIN,
        &fixture.scope,
        &fixture.env,
        &[],
        None,
    );
    assert!(
        exposed.is_some(),
        "the program the edited bins name is the one the install exposes"
    );
}

//endregion

//region the edits that do not end the refusal

#[test]
fn a_program_placed_by_its_own_installer_leaves_the_entry_refused_on_every_later_run() {
    let plan: String = plan_with(&format!("{TOOL_ID}@latest"), "{}");
    let lock: String = lock_text_of(
        &format!("{TOOL_ID}@latest"),
        "1.2.0",
        &[("linux-x64", &asset_url("v1.2.0", "tool-1.2.0-x86_64-unknown-linux-gnu.tar.gz"))],
    );
    let mut fixture: Fixture = Fixture::repo(&plan, &lock, MUSL_PLATFORM);
    no_github_token(&fixture);
    let printed: String = fixture.refusal(MUSL_PLATFORM);
    // What: the sentence says this step does not end the refusal, and why.
    // Why: `install` skips a tool by its `os` filter alone and reads the tool's own version directory, so a program
    //  no install of this tool placed is invisible to it (M-2's first part).
    assert!(
        printed.contains("A program placed by its own installer or by the system package manager"),
        "the refusal says a placement elsewhere does not end it: {printed}"
    );
    assert!(
        printed.contains("leaves it refused on every later run"),
        "the refusal says the entry refuses again on every later run: {printed}"
    );
    // What: the step, carried out: the program written into a directory the run's `PATH` holds.
    // Why: that is what a program's own installer and a system package manager leave, and the point of the control is
    //  that the entry is refused anyway.
    let placed: PathBuf = fixture._directory.path().join("placed-by-hand");
    fs::create_dir_all(&placed).expect("make the directory the program is placed in");
    super::super::fakes::write_executable(&placed.join(TOOL_BIN));
    let path: String = format!(
        "{}:{}",
        placed.display(),
        fixture
            .env
            .get("PATH")
            .unwrap_or("/usr/bin:/bin")
    );
    fixture.env = fixture.env.with("PATH", &path);
    let report: SyncReport = fixture.install();
    assert!(
        report
            .failed
            .iter()
            .any(|(id, _)| return id == TOOL_ID),
        "the entry is refused again though the program is on this machine: {:?}",
        report.failed
    );
    let report_again: SyncReport = fixture.install();
    assert!(
        report_again
            .failed
            .iter()
            .any(|(id, _)| return id == TOOL_ID),
        "and it is refused on the run after that too: {:?}",
        report_again.failed
    );
}

#[test]
fn a_new_entry_added_beside_the_refused_one_leaves_the_refused_entry_refused() {
    let plan: String = plan_with(&format!("{TOOL_ID}@latest"), "{}");
    let lock: String = lock_text_of(
        &format!("{TOOL_ID}@latest"),
        "1.2.0",
        &[("linux-x64", &asset_url("v1.2.0", "tool-1.2.0-x86_64-unknown-linux-gnu.tar.gz"))],
    );
    let fixture: Fixture = Fixture::repo(&plan, &lock, MUSL_PLATFORM);
    no_github_token(&fixture);
    fixture
        .runner
        .on("cargo binstall", fake_binstall(&[CARGO_BIN]));
    // What: the crate document the add reads its programs from.
    // Why: `install <request>` never guesses a bin name, so the registry answer is part of the step.
    fixture.http.serve(
        &format!("https://crates.io/api/v1/crates/{CARGO_CRATE}/{CARGO_VERSION}"),
        format!("{{\"version\": {{\"num\": \"{CARGO_VERSION}\", \"bin_names\": [\"{CARGO_BIN}\"]}}}}")
            .as_bytes(),
    );
    let printed: String = fixture.refusal(MUSL_PLATFORM);
    assert!(
        printed.contains("A new entry added beside it leaves this entry refused too"),
        "the refusal says a new entry beside this one does not end it: {printed}"
    );
    // What: the step, carried out: the request added the way `install <request>` adds it.
    // Why: the entry's id is the request's own text and it is appended beside the refused one, which is exactly the
    //  edit the sentence warns about.
    let tools: Vec<LockedTool> = fixture.lock().tools;
    let context: Context = fixture.context(&tools);
    add_named_tools(
        &context,
        &[format!("cargo:{CARGO_CRATE}@{CARGO_VERSION}")],
        None,
        nothing_stops_the_run,
    )
    .expect("the request is added to the plan");
    let report: SyncReport = fixture.install();
    assert!(
        report
            .failed
            .iter()
            .any(|(id, _)| return id == TOOL_ID),
        "the refused entry is refused again after the new one was added: {:?}",
        report.failed
    );
    assert!(
        report
            .installed
            .iter()
            .any(|id| return id == &format!("cargo:{CARGO_CRATE}")),
        "the new entry itself installed, which is what makes the failure the old entry's: {:?}",
        report.installed
    );
}

#[test]
fn a_pipx_request_is_not_a_form_install_can_add() {
    let plan: String = plan_with(&format!("{TOOL_ID}@latest"), "{}");
    let lock: String = lock_text_of(
        &format!("{TOOL_ID}@latest"),
        "1.2.0",
        &[("linux-x64", &asset_url("v1.2.0", "tool-1.2.0-x86_64-unknown-linux-gnu.tar.gz"))],
    );
    let fixture: Fixture = Fixture::repo(&plan, &lock, MUSL_PLATFORM);
    no_github_token(&fixture);
    let printed: String = fixture.refusal(MUSL_PLATFORM);
    assert!(
        printed.contains("adds no `pipx:` request at all"),
        "the refusal says install adds no pipx request: {printed}"
    );
    let tools: Vec<LockedTool> = fixture.lock().tools;
    let context: Context = fixture.context(&tools);
    let error: ToolchainError = add_named_tools(
        &context,
        &["pipx:black".to_string()],
        None,
        nothing_stops_the_run,
    )
    .expect_err("a pipx request selects no route this command can add");
    assert!(
        error.text().contains("which this command cannot add"),
        "the add refuses a pipx request and says so: {}",
        error.text()
    );
}

//endregion

//region the glob the sentence said could not help

/// The release of the state where a glob of the person's own left one platform out.
const GLOB_RELEASE: [Asset; 2] = [
    Asset {
        name: "tool-linux-x64.tar.gz",
        body: "the x86_64 linux build",
    },
    Asset {
        name: "tool-linux-arm64.tar.gz",
        body: "the aarch64 linux build",
    },
];

#[test]
fn widening_the_glob_the_plan_carries_gives_the_platform_the_row_it_left_out() {
    let plan: String = plan_with(
        &format!("{TOOL_ID}@latest"),
        "{\"asset\": \"tool-linux-x64-*\"}",
    );
    let lock: String = lock_text_of(
        &format!("{TOOL_ID}@latest"),
        "1.2.0",
        &[("linux-x64", &asset_url("v1.2.0", "tool-linux-x64.tar.gz"))],
    );
    let fixture: Fixture = Fixture::repo(&plan, &lock, GLOB_PLATFORM);
    no_github_token(&fixture);
    serve_release(&fixture, "v1.2.0", &GLOB_RELEASE, true);
    tar_unpacks_the_program(&fixture);
    let printed: String = fixture.refusal(GLOB_PLATFORM);
    // What: the glob clause says a pattern of the person's own can settle the state it made.
    // Why: the glob is applied to every platform, so a pattern written for one CPU's name leaves the other without a
    //  row, and loosening or removing it is the edit that gives it one (M-3).
    assert!(
        printed.contains("a pattern of your own that matches none of the release's names takes every name away"),
        "the refusal says the person's own glob can settle the state it made: {printed}"
    );
    // What: the step, carried out: the pattern removed from the entry.
    // Why: `options.asset` is a resolution-affecting field, so the named update re-resolves the entry with it gone.
    fixture.write_plan(&plan_with(&format!("{TOOL_ID}@latest"), "{}"));
    fixture.update_named(TOOL_ID);
    assert_eq!(
        fixture.row_url(GLOB_PLATFORM).as_deref(),
        Some(asset_url("v1.2.0", "tool-linux-arm64.tar.gz").as_str()),
        "the entry with no pattern gives this platform the row the release carries"
    );
    let report: SyncReport = fixture.install();
    assert!(
        report.failed.is_empty(),
        "the install after the edit does not refuse: {:?}",
        report.failed
    );
}

/// The release whose only Linux assets are GPU builds.
const GPU_RELEASE: [Asset; 3] = [
    Asset {
        name: "tool-linux-x86_64-cuda.tar.gz",
        body: "the x86_64 cuda build",
    },
    Asset {
        name: "tool-linux-aarch64-cuda.tar.gz",
        body: "the aarch64 cuda build",
    },
    Asset {
        name: "tool-linux-x86_64.vulkan.tar.gz",
        body: "the x86_64 vulkan build",
    },
];

#[test]
fn a_glob_that_names_a_gpu_build_lets_it_through_and_the_install_after_it_does_not_refuse() {
    let plan: String = plan_with(&format!("{TOOL_ID}@latest"), "{}");
    let lock: String = lock_text_of(
        &format!("{TOOL_ID}@latest"),
        "1.2.0",
        &[(
            "linux-x64",
            &asset_url("v1.2.0", "tool-linux-x86_64-cuda.tar.gz"),
        )],
    );
    let fixture: Fixture = Fixture::repo(&plan, &lock, GLOB_PLATFORM);
    no_github_token(&fixture);
    serve_release(&fixture, "v1.2.0", &GPU_RELEASE, true);
    tar_unpacks_the_program(&fixture);
    let printed: String = fixture.refusal(GLOB_PLATFORM);
    // What: the glob clause says a pattern that names a GPU build is the way to ask for one.
    // Why: the chooser drops a GPU name unless the plan's pattern matched it, which was the one edit the sentence
    //  ruled out (M-3).
    assert!(
        printed.contains("it can let a GPU build's name through"),
        "the refusal says a glob can ask for a GPU build: {printed}"
    );
    // What: the step, carried out: the pattern added to the entry.
    // Why: the row this platform lacks is the GPU build's, which no pattern names today.
    fixture.write_plan(&plan_with(
        &format!("{TOOL_ID}@latest"),
        "{\"asset\": \"*-cuda*\"}",
    ));
    fixture.update_named(TOOL_ID);
    assert_eq!(
        fixture.row_url(GLOB_PLATFORM).as_deref(),
        Some(asset_url("v1.2.0", "tool-linux-aarch64-cuda.tar.gz").as_str()),
        "the pattern that names the GPU build gives this platform its row"
    );
    let report: SyncReport = fixture.install();
    assert!(
        report.failed.is_empty(),
        "the install after the edit does not refuse: {:?}",
        report.failed
    );
}

//endregion

//region a tool this repository publishes

/// The id the plan of this repository gives its own shadow.
const OWN_TOOL_ID: &str = "mpm-shadow";

/// The tag prefix this repository's tags of that program carry.
const OWN_TAG_PREFIX: &str = "monochromatic-mpm-shadow-v";

/// The release workflow whose build jobs decide whether a release of this repository carries a `musl` build.
const RELEASE_WORKFLOW: &str = "../../../.github/workflows/cargo-publish.yml";

/// What:
/// The four build jobs of `.github/workflows/cargo-publish.yml` that build this repository's shadow tools.
/// Why:
/// The clause the refusal prints for one of these tools is a fact about those matrices,
/// and this control names the four jobs so a control that read the file and found none of them fails instead of
/// passing silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHADOW_BUILD_JOBS = ['ss-build-binary', 'ms-build-binary', 'ps-build-binary', 'cgs-build-binary'];
/// ```
const SHADOW_BUILD_JOBS: [&str; 4] = [
    "ss-build-binary",
    "ms-build-binary",
    "ps-build-binary",
    "cgs-build-binary",
];

/// What:
/// The targets one job of the workflow builds,
/// read from the `include:` list of its `matrix:`.
/// Why:
/// The list is the whole answer to "does a release of that program carry a `musl` build",
/// and reading the file is what keeps the refusal's sentence from going stale in silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetsOf(text: string, job: string): string[]
/// ```
fn targets_of(
    text: &str,
    job: &str,
) -> Vec<String> {
    let header: String = format!("  {job}:");
    let mut inside: bool = false;
    let mut targets: Vec<String> = Vec::new();
    for line in text.lines() {
        if line == header {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        // What: the next job's own header ends this job's block.
        // Why: the workflow writes every job at two spaces of indentation, so that is where a block ends.
        if line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':') {
            break;
        }
        if let Some(target) = line.trim_start().strip_prefix("- target: ") {
            targets.push(target.trim().to_string());
        }
    }
    return targets;
}

#[test]
fn no_shadow_tool_release_carries_a_musl_build_which_is_what_the_refusal_cites() {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(RELEASE_WORKFLOW);
    let text: String = fs::read_to_string(&path).expect("read the release workflow");
    let mut found: usize = 0;
    for job in SHADOW_BUILD_JOBS {
        let targets: Vec<String> = targets_of(&text, job);
        if targets.is_empty() {
            continue;
        }
        found += 1;
        let musl: Vec<&String> = targets
            .iter()
            .filter(|target| return target.contains("musl"))
            .collect();
        assert!(
            musl.is_empty(),
            "the job {job} of {RELEASE_WORKFLOW} now builds {musl:?}: the refusal's clause that a release of this \
             repository's shadow tools carries no `musl` build has gone stale, so change that clause (and this \
             control) in the same round"
        );
    }
    // What: all four jobs were found, so a renamed job fails here instead of quietly leaving nothing to check.
    // Why: a walk that read no matrix would report four clean ones.
    assert_eq!(
        found,
        SHADOW_BUILD_JOBS.len(),
        "every shadow tool's build job is still named in {RELEASE_WORKFLOW}"
    );
}

/// The plan of this repository's own shadow,
/// whose releases no `musl` target builds today.
fn own_plan() -> String {
    return format!(
        "{{\n  \"schemaVersion\": 1,\n  \"tools\": {{\n    \"{OWN_TOOL_ID}\": {{\n      \"request\": \"github:Aquaticats/Monochromatic@latest\",\n      \"route\": \"archive\",\n      \"bins\": [\"{OWN_TOOL_ID}\"],\n      \"options\": {{ \"tagPrefix\": \"{OWN_TAG_PREFIX}\" }}\n    }}\n  }}\n}}\n"
    );
}

#[test]
fn a_tool_this_repository_publishes_is_told_that_its_musl_build_is_a_build_from_a_checkout() {
    let plan: String = own_plan();
    let lock: String = format!(
        "{{\"schemaVersion\":1,\"tools\":{{\"{OWN_TOOL_ID}\":{{\"request\":\"github:Aquaticats/Monochromatic@latest\",\"version\":\"0.2.7\",\"route\":\"archive\",\"bins\":[\"{OWN_TOOL_ID}\"],\"env\":{{}},\"options\":{{\"tagPrefix\":\"{OWN_TAG_PREFIX}\"}},\"artifacts\":{{\"linux-arm64\":{{\"url\":\"https://example.invalid/a.tar.gz\",\"sha256\":\"{sha}\"}},\"linux-x64\":{{\"url\":\"https://example.invalid/b.tar.gz\",\"sha256\":\"{sha}\"}}}}}}}}}}",
        sha = crate::toolchain::hash::sha256_hex(b"an archive")
    );
    let fixture: Fixture = Fixture::repo(&plan, &lock, MUSL_PLATFORM);
    let printed: String = fixture.refusal(MUSL_PLATFORM);
    // What: the fact that makes a `cargo:` request no step: this repository's crates are installed with compiling
    //  switched off, so a crate request never builds one from source (M-1).
    // Why: the sentence offered `cargo:` as a step that ends the refusal for every tool.
    assert!(
        printed.contains("a `cargo:` request for one of this repository's crates never compiles"),
        "the refusal says a cargo request never builds this repository's crates: {printed}"
    );
    // What: the step that does work, with the command and the target it builds for.
    // Why: a `musl` copy of this tool is built from a checkout, and no release archive is one; naming the target is
    //  what makes the command runnable.
    assert!(
        printed.contains("`cargo build --release --target x86_64-unknown-linux-musl`"),
        "the refusal prints the build from a checkout with this platform's target: {printed}"
    );
    assert!(
        printed.contains("`target/x86_64-unknown-linux-musl/release/mpm-shadow`"),
        "the refusal names the binary that build writes: {printed}"
    );
    // What: where the claim about releases comes from, and how it stops being true.
    // Why: a later release that does carry a `musl` asset must make the version step true again rather than
    //  contradict the sentence, so the sentence names the job whose matrix decides it.
    assert!(
        printed.contains(".github/workflows/cargo-publish.yml"),
        "the refusal names the workflow whose build job decides that: {printed}"
    );
    assert!(
        printed.contains("where one does, that version step is"),
        "the refusal says what becomes true once a release carries a `musl` build: {printed}"
    );
    // What: the arm64 platform's own target, so the command is not written for one CPU only.
    let arm: String = fixture.refusal("linux-arm64-musl");
    assert!(
        arm.contains("`cargo build --release --target aarch64-unknown-linux-musl`"),
        "the refusal prints the arm64 target on an arm64 platform: {arm}"
    );
    assert!(
        arm.contains("`target/aarch64-unknown-linux-musl/release/mpm-shadow`"),
        "the refusal names the arm64 binary that build writes: {arm}"
    );
}

#[test]
fn a_tool_of_another_repository_is_not_told_to_build_a_checkout() {
    let fixture: Fixture = fixture_of_the_version_step();
    let printed: String = fixture.refusal(MUSL_PLATFORM);
    assert!(
        !printed.contains("cargo build --release"),
        "a third-party tool is told no build from a checkout: {printed}"
    );
    assert!(
        !printed.contains("this repository publishes"),
        "a third-party tool is not called one of this repository's: {printed}"
    );
}

//endregion

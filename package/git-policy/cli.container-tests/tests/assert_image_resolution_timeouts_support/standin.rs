//! What:
//!  Creates one disposable inert Podman stand-in fixture with its own call log and closed environment.
//! Why:
//!  Every held case needs a stand-in whose held answer also starts a child process,
//!  and whose directory is unique so the process table look names only this control's processes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await using standIn = await createStandIn({ pull: heldAnswer, inspect: ... });
//! ```

use crate::assert_image_resolution_timeouts_support::process_table::end_processes_naming;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::path::PathBuf;
use tempfile::TempDir;

/// Shared base under the package build directory where disposable stand-in folders are made.
const STANDIN_FIXTURE_BASE: &str = "target/assert-image-resolution-timeouts-tests";

/// Prefix of one disposable stand-in folder.
const STANDIN_FIXTURE_PREFIX: &str = "case-";

/// Name of the stand-in program a `podman` lookup finds first.
const STANDIN_PROGRAM_NAME: &str = "podman";

/// File holding the answers this stand-in replies with.
const STANDIN_CONFIG_FILE: &str = "standin-config.json";

/// File holding the calls this stand-in recorded.
const STANDIN_LOG_FILE: &str = "calls.jsonl";

/// One disposable inert Podman stand-in fixture.
pub struct StandinFixture {
    /// Disposable root holding the stand-in,
    /// its configuration,
    /// its log and its child folders.
    pub root: TempDir,
    /// Configuration file path the stand-in reads.
    pub config_path: PathBuf,
    /// Call log path the stand-in appends and its child names in its arguments.
    pub log_path: PathBuf,
}

impl StandinFixture {
    /// Creates a stand-in fixture with the given answer configuration.
    pub fn new(config: &Value) -> StandinFixture {
        // What: `base` is the shared build directory under the crate manifest.
        // Why:  Every fixture stays inside the package's build area and leaves no host path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const base = join(manifestDir, 'target/assert-image-resolution-timeouts-tests');
        // ```
        let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(STANDIN_FIXTURE_BASE);
        fs::create_dir_all(base.as_path()).expect("stand-in fixture base directory exists");
        // What: `root` is this call's own disposable folder.
        // Why:  Another control's stand-in directory never shares this folder name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const root = await mkdtemp(join(base, 'case-'));
        // ```
        let root: TempDir = tempfile::Builder::new()
            .prefix(STANDIN_FIXTURE_PREFIX)
            .tempdir_in(base.as_path())
            .expect("stand-in fixture directory is made");
        // What: the child HOME and runtime directories sit inside the fixture.
        // Why:  The child environment is closed and names only this fixture's paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // mkdir(join(root.path(), 'home')); mkdir(join(root.path(), 'runtime'));
        // ```
        fs::create_dir_all(root.path().join("home")).expect("stand-in fixture home exists");
        fs::create_dir_all(root.path().join("runtime")).expect("stand-in fixture runtime exists");
        // What: `bin` is the only folder on the child's PATH.
        // Why:  A `podman` lookup resolves this stand-in and reaches no host client.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const bin = join(root.path(), 'bin');
        // ```
        let bin: PathBuf = root.path().join("bin");
        fs::create_dir_all(bin.as_path()).expect("stand-in bin exists");
        // What: `helper` is the built native stand-in executable.
        // Why:  The fixture starts the Rust stand-in rather than a script.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const helper = process.env.CARGO_BIN_EXE_base_image_command_podman_stand_in;
        // ```
        let helper: &str = env!("CARGO_BIN_EXE_base_image_command_podman_stand_in");
        // What: `program_path` is the `podman` name a PATH lookup finds.
        // Why:  The resolver starts `podman` by name without a shell.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const programPath = join(bin, 'podman');
        // ```
        let program_path: PathBuf = bin.join(STANDIN_PROGRAM_NAME);
        symlink(helper, program_path.as_path()).expect("podman stand-in link is made");
        // What: `config_path` holds the answers this fixture's stand-in replies with.
        // Why:  The production resolver only chooses verbs and reads the stand-in's output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const configPath = join(root.path(), 'standin-config.json');
        // ```
        let config_path: PathBuf = root.path().join(STANDIN_CONFIG_FILE);
        let config_text: String =
            serde_json::to_string_pretty(config).expect("stand-in configuration serializes");
        fs::write(config_path.as_path(), config_text).expect("stand-in configuration is written");
        // What: `log_path` is where the stand-in appends each call's arguments.
        // Why:  Its child also carries this path in its arguments, so the process look finds it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const logPath = join(root.path(), 'calls.jsonl');
        // ```
        let log_path: PathBuf = root.path().join(STANDIN_LOG_FILE);
        return StandinFixture {
            root,
            config_path,
            log_path,
        };
    }

    /// Returns the complete closed environment a resolver call receives.
    pub fn environment(&self) -> BTreeMap<String, String> {
        // What: `environment` owns every variable handed to the child tree.
        // Why:  The child inherits nothing from the test process, such as a session bus.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const environment: Record<string, string> = {};
        // ```
        let mut environment: BTreeMap<String, String> = BTreeMap::new();
        // What: the stand-in folder is the whole PATH.
        // Why:  No host `podman` or other tool can be reached through PATH.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // environment.PATH = join(root.path(), 'bin');
        // ```
        let bin_text: String = self.root.path().join("bin").to_string_lossy().into_owned();
        environment.insert(String::from("PATH"), bin_text);
        // What: HOME and XDG_RUNTIME_DIR name disposable folders inside this fixture.
        // Why:  No real user state is read or written.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // environment.HOME = join(root.path(), 'home');
        // // environment.XDG_RUNTIME_DIR = join(root.path(), 'runtime');
        // ```
        let home_text: String = self.root.path().join("home").to_string_lossy().into_owned();
        environment.insert(String::from("HOME"), home_text);
        let runtime_text: String = self
            .root
            .path()
            .join("runtime")
            .to_string_lossy()
            .into_owned();
        environment.insert(String::from("XDG_RUNTIME_DIR"), runtime_text);
        // What: disables host disk-weight probing as the base image corpus does.
        // Why:  The stand-in answers do not depend on cgroup limits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // environment.CONTAINER_LIMIT_DISK_WEIGHT = 'off';
        // ```
        environment.insert(
            String::from("CONTAINER_LIMIT_DISK_WEIGHT"),
            String::from("off"),
        );
        // What: names the configuration and call log the stand-in reads and writes.
        // Why:  Each fixture owns its own answers and records.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // environment.BASE_IMAGE_STANDIN_CONFIG = configPath;
        // // environment.BASE_IMAGE_STANDIN_LOG = logPath;
        // ```
        let config_text: String = self.config_path.to_string_lossy().into_owned();
        environment.insert(String::from("BASE_IMAGE_STANDIN_CONFIG"), config_text);
        let log_text: String = self.log_path.to_string_lossy().into_owned();
        environment.insert(String::from("BASE_IMAGE_STANDIN_LOG"), log_text);
        return environment;
    }

    /// Returns the stand-in directory text used to find this fixture's processes.
    pub fn directory_text(&self) -> String {
        // What: `to_string_lossy` renders the unique root path as text.
        // Why:  The stand-in's child carries a file path under this root in its arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // root.path().toString()
        // ```
        return self.root.path().to_string_lossy().into_owned();
    }

    /// Reads the calls recorded so far,
    /// keeping their arguments unnormalized.
    pub fn read_raw_calls(&self) -> Vec<Vec<String>> {
        // What: reads the call log or treats a missing log as no calls.
        // Why:  A case whose resolver refused before pulling still recorded none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // const text = await readFileOrNothing({ path: logPath });
        // ```
        let text: String = fs::read_to_string(self.log_path.as_path()).unwrap_or_default();
        // What: `calls` collects one argument list per non-empty line.
        // Why:  The stand-in appends one JSON argument array per call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // return text.split('\n').filter(Boolean).map((line) => JSON.parse(line));
        // ```
        let mut calls: Vec<Vec<String>> = Vec::new();
        for line in text.split('\n') {
            if line.is_empty() {
                continue;
            }
            // What: parses one recorded argument array.
            // Why:  The call log contract is JSON string arrays.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // JSON.parse(line) as string[]
            // ```
            let arguments: Vec<String> =
                serde_json::from_str(line).expect("stand-in call line is a JSON string array");
            calls.push(arguments);
        }
        return calls;
    }
}

impl Drop for StandinFixture {
    fn drop(&mut self) {
        // What: ends any process whose arguments still name this fixture directory.
        // Why:  A failed assertion or early panic leaves no stand-in child running.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // await endsProcessesNaming({ text: directory });
        // ```
        end_processes_naming(self.directory_text().as_str());
    }
}

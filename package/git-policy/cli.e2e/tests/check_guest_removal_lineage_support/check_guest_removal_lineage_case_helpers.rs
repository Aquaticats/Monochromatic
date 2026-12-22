//! What:
//!  Stand-in configuration,
//!  disposable snapshot root,
//!  log listing and reporter
//!  support for the removal-lineage reference fixtures.
//! Why:
//!  These builders keep each test module small while sharing the captured
//!  stand-in behavior and file-mode/list normalization.

use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use serde_json::{
    Map,
    Value,
};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::os::unix::fs::symlink;
use std::path::{
    Path,
    PathBuf,
};

use super::object_of;

/// Build one tiny repository-shaped package root for the snapshot copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // write one small file per CRATE_ENTRIES entry
/// ```
pub fn tiny_package_root(case_dir: &Path) -> PathBuf {
    // Create one placeholder file for each crate snapshot entry.
    // Why: The production copy runs against a tiny tree instead of the full checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = join(caseDir, 'package-source'); ...
    // ```
    let root: PathBuf = case_dir.join("package-source");
    for crate_entries in CRATE_ENTRIES {
        for name in crate_entries.names {
            let entry_path: PathBuf = root.join(crate_entries.crate_folder).join(name);
            if let Some(parent) = entry_path.parent() {
                fs::create_dir_all(parent).expect("snapshot parent folder");
            }
            fs::write(entry_path.as_path(), "source\n").expect("snapshot source file");
        }
    }
    return root;
}

/// Link the native stand-in binary under the three program names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const name of ['node', 'tar', 'mvm']) symlink(standIn, join(caseDir, 'bin', name));
/// ```
pub fn write_standin_links(case_dir: &Path) {
    // Make one bin folder and link the helper under node, tar and mvm.
    // Why: The runner finds each program by name on the child's PATH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(caseDir, 'bin')); symlink(standIn, join(caseDir, 'bin', name));
    // ```
    let bin_dir: PathBuf = case_dir.join("bin");
    fs::create_dir_all(bin_dir.as_path()).expect("stand-in bin folder");
    let stand_in: &str = env!("CARGO_BIN_EXE_check_guest_removal_lineage_stand_in");
    for program in ["node", "tar", "mvm"] {
        let link_path: PathBuf = bin_dir.join(program);
        symlink(stand_in, link_path.as_path()).expect("stand-in link");
    }
}

/// Write the merged stand-in configuration for one fixture case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(caseDir, 'standin.json'), JSON.stringify(config, null, 2));
/// ```
pub fn write_standin_config(
    case_dir: &Path,
    input: &Value,
    full_markers: &[String],
) {
    // Start from the case's standin object and merge its explicit fields.
    // Why: The capture probe composed the same effective stand-in document.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const config = structuredClone(input.standin ?? {});
    // ```
    let mut config: Map<String, Value> = match input["standin"].as_object() {
        Some(members) => members.clone(),
        None => Map::new(),
    };
    // Ensure the pull content map exists.
    // Why: Captured arm and build log contents belong to named guest files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // config.pullContentByFile ??= {};
    // ```
    config
        .entry(String::from("pullContentByFile"))
        .or_insert_with(|| return Value::Object(Map::new()));
    {
        let pull_content = config
            .get_mut("pullContentByFile")
            .and_then(Value::as_object_mut)
            .expect("pull content map");
        if let Some(content) = input.get("armLogContent").and_then(Value::as_str) {
            pull_content.insert(
                String::from("removal-lineage-arm.log"),
                Value::String(content.to_owned()),
            );
        }
        if let Some(content) = input.get("buildPullContent").and_then(Value::as_str) {
            pull_content.insert(
                String::from("removal-lineage-build.log"),
                Value::String(content.to_owned()),
            );
        }
        if let Some(content) = input.get("armShellPullContent").and_then(Value::as_str) {
            pull_content.insert(
                String::from("removal-lineage-arm-shell.log"),
                Value::String(content.to_owned()),
            );
        }
        if !pull_content.contains_key("removal-lineage-arm.log") {
            pull_content.insert(
                String::from("removal-lineage-arm.log"),
                Value::String(format!("{}\n", full_markers.join("\n"))),
            );
        }
    }
    if let Some(last_line) = input.get("armShellLastLine").and_then(Value::as_str) {
        // Ensure the last-line map exists and override the arm shell log answer.
        // Why: A failed shell status is configured through its DONE line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // config.lastLineByFile ??= {}; config.lastLineByFile['removal-lineage-arm-shell.log'] = lastLine;
        // ```
        config
            .entry(String::from("lastLineByFile"))
            .or_insert_with(|| return Value::Object(Map::new()));
        if let Some(last_line_map) = config
            .get_mut("lastLineByFile")
            .and_then(Value::as_object_mut)
        {
            last_line_map.insert(
                String::from("removal-lineage-arm-shell.log"),
                Value::String(last_line.to_owned()),
            );
        }
    }
    // Write the JSON configuration inside the case folder.
    // Why: The native stand-in reads its answer behavior from this file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(caseDir, 'standin.json'), JSON.stringify(config));
    // ```
    let text: String = serde_json::to_string_pretty(&Value::Object(config))
        .expect("stand-in configuration serializes");
    fs::write(case_dir.join("standin.json"), format!("{text}\n")).expect("stand-in config");
}

/// Format a path's permission bits as four octal digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (statSync(path).mode & 0o777).toString(8).padStart(4, '0');
/// ```
pub fn mode_of(path: &Path) -> String {
    // Mask the metadata mode to the permission bits and pad to four digits.
    // Why: Fixture records state modes as four octal characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (statSync(path).mode & 0o777).toString(8).padStart(4, '0');
    // ```
    let metadata = fs::metadata(path).expect("path metadata");
    return format!("{:04o}", metadata.mode() & 0o777);
}

/// List one log folder's directories and files as the fixture records them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { files, directories } = listLogEntries(logDir);
/// ```
pub fn list_log_entries(log_dir: &Path) -> (Vec<Value>, Vec<Value>) {
    // Walk the log folder in sorted name order and stop before snapshot contents.
    // Why: The snapshot's recursive copied contents are documented as excluded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!existsSync(logDir)) return { files: [], directories: [] };
    // ```
    let mut files: Vec<Value> = Vec::new();
    let mut directories: Vec<Value> = Vec::new();
    if !log_dir.exists() {
        return (files, directories);
    }
    fn walk(
        current: &Path,
        relative: &str,
        files: &mut Vec<Value>,
        directories: &mut Vec<Value>,
    ) {
        // Read entries and sort them by file name before descending.
        // Why: The capture wrote entries in one sorted order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const entry of readdirSync(current).sort()) { ... }
        // ```
        let mut entries: Vec<PathBuf> = Vec::new();
        for entry in fs::read_dir(current).expect("log folder readable") {
            entries.push(entry.expect("log entry readable").path());
        }
        entries.sort_by(|left, right| {
            return left
                .file_name()
                .cmp(&right.file_name());
        });
        for path in entries {
            let name: String = path
                .file_name()
                .expect("entry name")
                .to_string_lossy()
                .into_owned();
            let rel_path: String = if relative.is_empty() {
                name
            } else {
                format!("{relative}/{name}")
            };
            let metadata = fs::metadata(path.as_path()).expect("entry metadata");
            if metadata.is_dir() {
                if rel_path == "snapshot" || rel_path.starts_with("snapshot/") {
                    if rel_path == "snapshot" {
                        directories.push(object_of(vec![
                            ("path", Value::String(rel_path)),
                            (
                                "mode",
                                Value::String(mode_of(path.as_path())),
                            ),
                        ]));
                    }
                    continue;
                }
                directories.push(object_of(vec![
                    ("path", Value::String(rel_path.clone())),
                    ("mode", Value::String(mode_of(path.as_path()))),
                ]));
                walk(path.as_path(), rel_path.as_str(), files, directories);
            } else {
                let bytes: Vec<u8> = fs::read(path.as_path()).expect("log file readable");
                let mut fields: Vec<(&str, Value)> = vec![
                    ("path", Value::String(rel_path)),
                    ("mode", Value::String(mode_of(path.as_path()))),
                ];
                if bytes.len() <= 20_000 {
                    fields.push((
                        "content",
                        Value::String(String::from_utf8_lossy(bytes.as_slice()).into_owned()),
                    ));
                } else {
                    fields.push(("size", Value::from(bytes.len() as u64)));
                }
                files.push(object_of(fields));
            }
        }
    }
    walk(log_dir, "", &mut files, &mut directories);
    return (files, directories);
}

/// A reporter that records the captured stdout and stderr lines in strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const log = []; const error = [];
/// ```
#[derive(Default)]
pub struct RecordingReporter {
    /// Lines the production reporter would print to standard output.
    pub stdout: String,
    /// Lines the production reporter would print to standard error.
    pub stderr: String,
}

impl GuestRunReporter for RecordingReporter {
    /// Record the kept-guest line.
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        // Append the captured keep line with a newline.
        // Why: Terminal output compares byte for byte with the fixture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // log.push(`${label}: --keep-guest kept '${chosen.name}' to inspect and destroy`);
        // ```
        self.stdout.push_str(&format!(
            "{label}: --keep-guest kept '{}' to inspect and destroy\n",
            chosen.name
        ));
    }

    /// Record the line saying creation refused and no guest was destroyed.
    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        // Append the no-guest-destroyed error line.
        // Why: The fixture records this line when create refused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(`${label}: no guest was destroyed, because this run did not create '${chosen.name}'`);
        // ```
        self.stderr.push_str(&format!(
            "{label}: no guest was destroyed, because this run did not create '{}'\n",
            chosen.name
        ));
    }

    /// Record the line saying destruction also failed after a work refusal.
    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        // Append the captured destruction-also-failed line.
        // Why: The work error stays reported while this line keeps the destruction news.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(`git-policy guest run: destroying '${chosen.name}' also failed: ${String(destruction)}`);
        // ```
        self.stderr.push_str(&format!(
            "git-policy guest run: destroying '{}' also failed: {}: {}\n",
            chosen.name,
            destruction.name(),
            destruction.message()
        ));
    }
}

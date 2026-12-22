//! What:
//!  Normalization,
//!  command trace reading and artifact collection for propagation cases.
//! Why:
//!  The captured logs and calls use disposable path placeholders and explicit
//!  modes,
//!  and the Rust replay compares the same records.

use crate::check_guest_propagation_reference_records::{
    RecordedArtifacts,
    RecordedCommand,
    RecordedFile,
};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The path substitutions applied to every recorded text.
/// Why:
///  The capture stored the disposable work and case roots as placeholders,
///  and the Rust replay must produce the same spelling.
pub struct Normalizer {
    /// The real recipe path replaced by the inert capture literal.
    recipe_path: String,
    /// The disposable work copy root.
    work_root: String,
    /// The disposable case root.
    case_root: String,
}

impl Normalizer {
    /// Build one normalizer for a disposable workspace.
    pub fn new(
        work_root: &Path,
        case_root: &Path,
    ) -> Normalizer {
        // Read the shared recipe path the Rust binding passes to node.
        // Why: The capture replaced that hard-wired path in its temporary
        // copy before execution.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const recipePath = resolve(...);
        // ```
        let recipe_path: String =
            git_policy_cli_container_tests::guest_options_recipe_step::guest_recipe_path()
                .to_string_lossy()
                .into_owned();
        return Normalizer {
            recipe_path,
            work_root: work_root.to_string_lossy().into_owned(),
            case_root: case_root.to_string_lossy().into_owned(),
        };
    }

    /// Replace disposable roots and the inert recipe path in one text.
    pub fn normalize(
        &self,
        text: &str,
    ) -> String {
        // Replace the recipe path first with the inert capture literal.
        // Why: The captured node arguments name that literal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // text.replaceAll(recipePath, '/guest-propagation-capture-inert/run-fixture.ts');
        // ```
        let with_recipe: String = text.replace(
            self.recipe_path.as_str(),
            "/guest-propagation-capture-inert/run-fixture.ts",
        );
        // Then replace the work and case roots with their placeholders.
        // Why: Those are the only temporary path prefixes in a fixture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // withRecipe.replaceAll(workRoot, '<work>').replaceAll(caseRoot, '<case>');
        // ```
        return with_recipe
            .replace(self.work_root.as_str(), "<work>")
            .replace(self.case_root.as_str(), "<case>");
    }
}

/// Four octal digits of one path's permissions.
fn mode_text(path: &Path) -> String {
    // Mask the mode to permission bits and format four octal digits.
    // Why: The capture records modes as four octal digits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // (statSync(path).mode & 0o777).toString(8).padStart(4, '0');
    // ```
    let mode: u32 = fs::metadata(path)
        .expect("artifact metadata is read")
        .permissions()
        .mode()
        & 0o777;
    return format!("{mode:04o}");
}

/// Read the JSON-line trace the inert stand-in wrote.
pub fn read_commands(
    trace_path: &Path,
    normalizer: &Normalizer,
) -> Vec<RecordedCommand> {
    // An absent trace means no command ran.
    // Why: Validation refusals start no child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = ''; try { text = readFileSync(tracePath, 'utf8'); } catch {}
    // ```
    let Ok(text) = fs::read_to_string(trace_path) else {
        return Vec::new();
    };
    // Parse one recorded command per nonempty line.
    // Why: The stand-in appends one JSON line per invocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.split('\n').filter(Boolean).map((line) => JSON.parse(line));
    // ```
    let mut commands: Vec<RecordedCommand> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        // Parse one line into the typed command record.
        // Why: The fixture schema is the same shape the stand-in wrote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const record = JSON.parse(line);
        // ```
        let mut record: RecordedCommand = serde_json::from_str(line).expect("trace line parses");
        // Normalize every argument word.
        // Why: Paths carry the case or work root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // record.arguments = record.arguments.map(normalize);
        // ```
        record.arguments = record
            .arguments
            .iter()
            .map(|word| return normalizer.normalize(word.as_str()))
            .collect();
        // Normalize every selected environment value.
        // Why: PATH and HOME carry disposable paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const key of Object.keys(record.environment)) record.environment[key] = normalize(record.environment[key]);
        // ```
        let mut environment: BTreeMap<String, String> = BTreeMap::new();
        for (name, value) in record.environment {
            environment.insert(name, normalizer.normalize(value.as_str()));
        }
        record.environment = environment;
        commands.push(record);
    }
    return commands;
}

/// Collect the log directory's directories,
/// modes and files.
pub fn collect_artifacts(
    base: &Path,
    normalizer: &Normalizer,
) -> RecordedArtifacts {
    // Start with empty maps when the log folder was never made.
    // Why: A validation refusal leaves no log folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directories = {}; const files = {};
    // ```
    let mut directories: BTreeMap<String, String> = BTreeMap::new();
    let mut files: BTreeMap<String, RecordedFile> = BTreeMap::new();
    if !base.exists() {
        return RecordedArtifacts {
            directories,
            files,
        };
    }
    // Record the root folder's mode.
    // Why: The driver states the owner-only folder mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // directories['.'] = modeOf(base);
    // ```
    directories.insert(String::from("."), mode_text(base));
    // Walk the folder with a work stack.
    // Why: The walk has no recursion and bounded depth comes from the tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pending = [[base, '']];
    // ```
    let mut pending: Vec<(PathBuf, String)> = vec![(base.to_path_buf(), String::new())];
    while let Some((directory, relative)) = pending.pop() {
        // Read entries and sort them by name.
        // Why: A stable traversal matches the captured directory records.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries = readdirSync(directory).sort();
        // ```
        let mut entries: Vec<_> = fs::read_dir(directory.as_path())
            .expect("artifact directory is read")
            .map(|entry| return entry.expect("artifact entry is read"))
            .collect();
        entries.sort_by_key(|entry| return entry.file_name());
        for entry in entries {
            // Build the relative path key.
            // Why: Artifact maps are keyed relative to the log folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const rel = relative ? relative + '/' + name : name;
            // ```
            let name: String = entry.file_name().to_string_lossy().into_owned();
            let full: PathBuf = entry.path();
            let rel: String = if relative.is_empty() {
                name
            } else {
                format!("{relative}/{name}")
            };
            let metadata = fs::metadata(full.as_path()).expect("artifact metadata is read");
            if metadata.is_dir() {
                // Record the directory mode.
                // Why: Snapshot and log folders state their modes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // directories[rel] = modeOf(full);
                // ```
                directories.insert(rel.clone(), mode_text(full.as_path()));
                // Skip the snapshot subtree's contents.
                // Why: The corpus keeps only its folder mode.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (rel === 'snapshot') continue;
                // ```
                if rel == "snapshot" {
                    continue;
                }
                pending.push((full, rel));
            } else if metadata.is_file() {
                // Read and normalize one artifact file.
                // Why: Logs are compared by mode and full content.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // files[rel] = { mode: modeOf(full), content: normalize(readFileSync(full, 'utf8')) };
                // ```
                let bytes: Vec<u8> = fs::read(full.as_path()).expect("artifact is read");
                let raw: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
                files.insert(
                    rel,
                    RecordedFile {
                        mode: mode_text(full.as_path()),
                        content: normalizer.normalize(raw.as_str()),
                    },
                );
            }
        }
    }
    return RecordedArtifacts {
        directories,
        files,
    };
}

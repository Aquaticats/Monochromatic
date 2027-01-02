//! What:
//!  Disposable fixture repository materialization,
//!  source edits,
//!  inert cargo setup and executable copying.
//! Why:
//!  Each captured executable case runs over a fresh repository-shaped tree with a native cargo stand-in
//!  and the compiled executable copied into the fuzz sidecar's bin folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // copy fixture files; write outcomes.json; copy run_fuzz_controls into package/git-policy/cli.fuzz/bin
//! ```

/// What:
///  `collect_relative_files` lists repository files for the restore check.
/// Why:
///  The test snapshots every source file before and after the executable runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collectRelativeFiles } from './fuzz_controls_executable_support.rs';
/// ```
use crate::fuzz_controls_executable_support::collect_relative_files;
/// What:
///  `field`,
///  `array`,
///  `string` and `path_text` read fixture fields and spell paths.
/// Why:
///  The materializer reads case operations and writes deterministic placeholders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { array, field, path_text, string } from './fuzz_controls_executable_support.rs';
/// ```
use crate::fuzz_controls_executable_support::{
    array,
    field,
    string,
};
/// What:
///  `SnapshotEntry`,
///  `CRATE_ENTRIES`,
///  `VERIFICATION_CRATE_ENTRIES` and `plants` drive the fixture tree the workflow copies.
///  Their sibling hardcoded lists would duplicate the snapshot and plant tables.
/// Why:
///  The copied snapshot and module files must match the tested workflow inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CRATE_ENTRIES } from './fuzz_options_snapshot.rs';
/// import { plants } from './fuzz_controls_plant_table.rs';
/// ```
use git_policy_cli_container_tests::fuzz_controls_plant::Plant;
use git_policy_cli_container_tests::fuzz_controls_plant_table::plants;
use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
use git_policy_cli_container_tests::fuzz_verification_inputs::VERIFICATION_CRATE_ENTRIES;
/// What:
///  `Value` is the captured case's overrides,
///  module edits and outcomes JSON.
///  Its sibling typed case records would duplicate the fixture schema.
/// Why:
///  Case inputs are read directly from the committed fixture value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown;
/// ```
use serde_json::Value;
/// What:
///  `fs` writes fixture files and copies the compiled executable,
///  and `Path`/`PathBuf` name them.
///  Their siblings `File` and `&str` alone would not express directory creation or joins.
/// Why:
///  Every case materializes files and copies one executable into its repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cpSync, mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///  `PermissionsExt` sets the copied executable's mode bits.
///  Its sibling `fs::Permissions` alone does not expose numeric modes.
/// Why:
///  The copied binary must stay runnable from its fixture path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmodSync(path, 0o755);
/// ```
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `DIRECTORY_ENTRIES` names the snapshot entry names that are folders in the fixture repository.
/// Why:
///  The copied fixture mirrors directory and file entries so the snapshot copy succeeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directoryEntries = new Set(['src', 'e2e', 'layout-allow-list', 'layout-placement', 'fixtures', 'data', '.config']);
/// ```
const DIRECTORY_ENTRIES: &[&str] = &[
    "src",
    "e2e",
    "layout-allow-list",
    "layout-placement",
    "fixtures",
    "data",
    ".config",
];

/// What:
///  `write_fixture_file` ensures a parent folder exists and writes one text file.
/// Why:
///  Fixture placeholders and edited module files need identical parent creation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, text);
/// ```
fn write_fixture_file(
    path: &Path,
    text: &str,
) {
    // What: Create the file's parent folders when it has a parent.
    // Why:  Nested snapshot and module paths start absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(dirname(path), { recursive: true });
    // ```
    if let Some(parent) = path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        panic!("create fixture folder {}: {error}", parent.display());
    }
    // What: Write the exact fixture text bytes.
    // Why:  Module edits depend on exact needle text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(path, text);
    // ```
    if let Err(error) = fs::write(path, text.as_bytes()) {
        panic!("write fixture file {}: {error}", path.display());
    }
}

/// What:
///  `materialize_repository` writes the wrapper snapshot entries,
///  the five cli.fuzz inputs and every plant module's fixture source.
///  `sources_only` leaves only the fuzz sidecar package folder marker for copy-refusal cases.
/// Why:
///  The executable copies and edits exactly these repository inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function materializePlantRepository(repository, sourcesOnly) { ... }
/// ```
pub fn materialize_repository(
    repository: &Path,
    sources_only: bool,
) {
    // What: Create the fixture repository root before any child path.
    // Why:  A source-only fixture still needs the sidecar marker folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(repository, { recursive: true });
    // ```
    if let Err(error) = fs::create_dir_all(repository) {
        panic!(
            "create fixture repository {}: {error}",
            repository.display()
        );
    }
    if sources_only {
        // What: Create only the sidecar folder marker for the missing-inputs case.
        // Why:  Location resolution finds a repository while every copied entry remains absent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(join(repository, 'package/git-policy/cli.fuzz'), { recursive: true });
        // ```
        let marker: PathBuf = repository
            .join("package")
            .join("git-policy")
            .join("cli.fuzz");
        if let Err(error) = fs::create_dir_all(marker.as_path()) {
            panic!("create fixture marker {}: {error}", marker.display());
        }
        return;
    }
    for crate_entry in CRATE_ENTRIES.iter().chain(VERIFICATION_CRATE_ENTRIES) {
        for name in crate_entry.names {
            // What: `target` is one snapshot entry path inside the fixture repository.
            // Why:  The package layout matches the real repository's snapshot list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const target = join(repository, 'package', crate.crateFolder, name);
            // ```
            let target: PathBuf = repository
                .join("package")
                .join(crate_entry.crate_folder)
                .join(name);
            // What: `package_relative` is the repository-relative path of this entry.
            // Why:  Placeholder text names the entry inside the fixture tree.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const packageRelative = `package/${crate.crateFolder}/${name}`;
            // ```
            let package_relative: String = format!("package/{}/{}", crate_entry.crate_folder, name);
            if DIRECTORY_ENTRIES.contains(name) {
                // What: Create a folder entry with one placeholder child file.
                // Why:  The copy follows the directory recursively like the real crate.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // mkdirSync(target, { recursive: true });
                // writeFileSync(join(target, name === 'src' ? 'placeholder.rs' : 'placeholder.txt'), `fixture:${packageRelative}\n`);
                // ```
                if let Err(error) = fs::create_dir_all(target.as_path()) {
                    panic!("create fixture folder {}: {error}", target.display());
                }
                let placeholder_name: &str = if *name == "src" {
                    "placeholder.rs"
                } else {
                    "placeholder.txt"
                };
                write_fixture_file(
                    target.join(placeholder_name).as_path(),
                    format!("fixture:{package_relative}\n").as_str(),
                );
            } else {
                // What: Write a file entry's deterministic placeholder content.
                // Why:  The snapshot copy only requires the file to exist.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // writeFileSync(target, `fixture:${packageRelative}\n`);
                // ```
                write_fixture_file(
                    target.as_path(),
                    format!("fixture:{package_relative}\n").as_str(),
                );
            }
        }
    }
    // What: Write the five cli.fuzz inputs copied as own inputs.
    // Why:  Their presence is checked in every captured cargo invocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(join(repository, 'package/git-policy/cli.fuzz/Cargo.toml'), ...);
    // ```
    crate::recorded_wrapper_crates::declare_recorded_crates(&repository.join("package"));
    // What: Add the waits crate the worktree_copy_owner plant edits to the made-up wrapper manifest.
    // Why:  The snapshot copies the wrapper's path crates from that manifest, so its module must be found there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declareWaitsLogsAndChecksumsCrate(join(repository, 'package'));
    // ```
    crate::fuzz_controls_planted_fixture_crates::declare_waits_logs_and_checksums_crate(
        repository.join("package").as_path(),
    );
    let inputs: [(&str, &str); 5] = [
        ("Cargo.toml", "fixture cli.fuzz manifest\n"),
        ("Cargo.lock", "fixture cli.fuzz lock\n"),
        ("src/lib.rs", "// fixture cli.fuzz source\n"),
        ("fuzz_targets/placeholder.rs", "// fixture fuzz target\n"),
        ("seed/placeholder.txt", "fixture seed\n"),
    ];
    for (relative_path, text) in inputs {
        let target: PathBuf = repository
            .join("package")
            .join("git-policy")
            .join("cli.fuzz")
            .join(relative_path);
        write_fixture_file(target.as_path(), text);
    }
    // What: Group each plant's needle texts by its crate folder and module file.
    // Why:  Each fixture module file must hold every edit's source text exactly once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const grouped = [];
    // for (const plant of plants) { ... }
    // ```
    let table: Vec<Plant> = plants();
    let mut grouped: Vec<(String, String, Vec<String>)> =
        Vec::<(String, String, Vec<String>)>::new();
    for plant in &table {
        // What: `found` locates an existing group for this crate and module.
        // Why:  Several plants may edit the same module file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let found = grouped.findIndex((group) => group.crate === plant.crate && group.module === plant.module);
        // ```
        let mut found: Option<usize> = None;
        for (index, group) in grouped.iter().enumerate() {
            if group.0 == plant.crate_name && group.1 == plant.module {
                found = Some(index);
                break;
            }
        }
        // What: Append a new group when this crate and module has none yet.
        // Why:  The module file is created once per crate and file name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (found === undefined) { grouped.push([plant.crate, plant.module, []]); found = grouped.length - 1; }
        // ```
        let group_index: usize = match found {
            Some(index) => index,
            None => {
                grouped.push((
                    String::from(plant.crate_name),
                    String::from(plant.module),
                    Vec::<String>::new(),
                ));
                grouped.len() - 1
            }
        };
        for edit in plant.edits {
            grouped[group_index].2.push(String::from(edit.from));
        }
    }
    // What: Write each grouped module file under its crate's src folder.
    // Why:  Source module discovery finds it by the file's own name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [crate, module, texts] of grouped) writeFile(join(repository, crate, 'src', module + '.rs'), body);
    // ```
    for (crate_name, module, texts) in &grouped {
        // What: `body` holds the module header and every plant needle line.
        // Why:  Each plant edit must find its source text exactly once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const body = `// Fixture module for ${module}\n${texts.join('\n')}\n`;
        // ```
        let body: String = format!("// Fixture module for {module}\n{}\n", texts.join("\n"));
        // What: `file` is the fixture module path inside its crate folder.
        // Why:  The planted workflow reads and restores this file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = join(repository, crate, 'src', module + '.rs');
        // ```
        let file: PathBuf = repository
            .join(crate_name)
            .join("src")
            .join(format!("{module}.rs"));
        write_fixture_file(file.as_path(), body.as_str());
    }
}

/// What:
///  `apply_overrides` removes or duplicates one plant edit's source text in its fixture module.
/// Why:
///  The edit-refusal cases need a needle matching zero or two times instead of one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const override of overrides) { ... }
/// ```
pub fn apply_overrides(
    repository: &Path,
    overrides: &[Value],
) {
    let table: Vec<Plant> = plants();
    for override_value in overrides {
        // What: `plant_index` selects the planted table row this override edits.
        // Why:  Overrides name their plant by table position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const plantIndex = override.plantIndex;
        // ```
        let plant_index: usize = match field(override_value, "plantIndex").as_u64() {
            Some(index) => index as usize,
            None => panic!("plantIndex is a number: {override_value}"),
        };
        // What: `mode` chooses removal or duplicate text insertion.
        // Why:  The two edit refusals need different occurrence counts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mode = override.mode;
        // ```
        let mode: &str = string(field(override_value, "mode"));
        // What: `plant` is the selected table row.
        // Why:  Its edits name the exact source texts to alter.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const plant = plants[plantIndex];
        // ```
        let plant: &Plant = &table[plant_index];
        for edit in plant.edits {
            // What: `file` is the fixture module holding this plant's source text.
            // Why:  The workflow finds and edits this same file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const file = join(repository, plant.crate, 'src', plant.module + '.rs');
            // ```
            let file: PathBuf = repository
                .join(plant.crate_name)
                .join("src")
                .join(format!("{}.rs", plant.module));
            // What: `original` reads the current module text before this edit.
            // Why:  Duplicate mode appends to the text it sees.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const original = readFileSync(file, 'utf8');
            // ```
            let original: String = match fs::read_to_string(file.as_path()) {
                Ok(text) => text,
                Err(error) => panic!("read override module {}: {error}", file.display()),
            };
            // What: `changed` applies the selected removal or duplication.
            // Why:  The fixture module then holds zero or two copies of the needle.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const changed = mode === 'remove' ? original.split(edit.from).join('') : `${original}${edit.from}\n`;
            // ```
            let changed: String = if mode == "remove" {
                original.split(edit.from).collect::<Vec<&str>>().join("")
            } else if mode == "duplicate" {
                format!("{original}{}\n", edit.from)
            } else {
                panic!("unknown override mode {mode}");
            };
            write_fixture_file(file.as_path(), changed.as_str());
        }
    }
}

/// What:
///  `apply_module_edits` removes or duplicates a fixture module file.
/// Why:
///  The missing and duplicate module cases exercise source-file resolution refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const edit of moduleEdits) { ... }
/// ```
pub fn apply_module_edits(
    repository: &Path,
    module_edits: &[Value],
) {
    for edit in module_edits {
        // What: `crate_name` and `module` name the fixture module file.
        // Why:  Source resolution looks the file up by those two names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const crate = edit.crate; const module = edit.module;
        // ```
        let crate_name: &str = string(field(edit, "crate"));
        let module: &str = string(field(edit, "module"));
        // What: `file` is the fixture module path.
        // Why:  Removal and duplication both start from this one file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = join(repository, crate, 'src', module + '.rs');
        // ```
        let file: PathBuf = repository
            .join(crate_name)
            .join("src")
            .join(format!("{module}.rs"));
        // What: `mode` chooses missing or duplicate module state.
        // Why:  Both refusal messages name the count and sorted paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mode = edit.mode;
        // ```
        let mode: &str = string(field(edit, "mode"));
        if mode == "remove" {
            // What: Delete the module file to produce zero matches.
            // Why:  The source refusal counts zero files named for the module.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // rmSync(file, { force: true });
            // ```
            if let Err(error) = fs::remove_file(file.as_path()) {
                panic!("remove module {}: {error}", file.display());
            }
        } else if mode == "duplicate" {
            // What: Copy the module file into a nested src folder.
            // Why:  Fresh discovery then finds two files with the same module name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // cpSync(file, join(repository, crate, 'src/nested', module + '.rs'));
            // ```
            let destination: PathBuf = repository
                .join(crate_name)
                .join("src")
                .join("nested")
                .join(format!("{module}.rs"));
            if let Some(parent) = destination.parent()
                && let Err(error) = fs::create_dir_all(parent)
            {
                panic!(
                    "create duplicate module folder {}: {error}",
                    parent.display()
                );
            }
            if let Err(error) = fs::copy(file.as_path(), destination.as_path()) {
                panic!("duplicate module {}: {error}", file.display());
            }
        } else {
            panic!("unknown module edit mode {mode}");
        }
    }
}

/// What:
///  `install_cargo` writes the recorded outcome array and copies the native cargo stand-in.
///  `cargo_present` false leaves only the outcomes file so a missing cargo start is exercised.
/// Why:
///  The executable invokes `cargo` from PATH and must observe recorded streams and statuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(programDirectory, 'outcomes.json'), JSON.stringify(outcomes));
/// copyFileSync(standIn, join(programDirectory, 'cargo'));
/// ```
pub fn install_cargo(
    program_directory: &Path,
    outcomes: &Value,
    cargo_present: bool,
) {
    // What: Create the stand-in program folder before writing beside it.
    // Why:  The outcome file and link live in the same folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(programDirectory, { recursive: true });
    // ```
    if let Err(error) = fs::create_dir_all(program_directory) {
        panic!(
            "create stand-in folder {}: {error}",
            program_directory.display()
        );
    }
    // What: Serialize the outcome array into outcomes.json.
    // Why:  The shared stand-in binary reads it on each invocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(programDirectory, 'outcomes.json'), JSON.stringify(outcomes));
    // ```
    let outcomes_text: String = match serde_json::to_string(outcomes) {
        Ok(text) => text,
        Err(error) => panic!("serialize outcomes: {error}"),
    };
    write_fixture_file(
        program_directory.join("outcomes.json").as_path(),
        outcomes_text.as_str(),
    );
    if !cargo_present {
        // What: Stop without creating a cargo program.
        // Why:  The start-failure case needs PATH to hold no cargo executable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What: Copy the native stand-in binary under the name cargo.
    // Why:  The stand-in finds its case folder from its own regular executable path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // copyFileSync(standIn, join(programDirectory, 'cargo'));
    // ```
    let link: PathBuf = program_directory.join("cargo");
    if let Err(error) = fs::copy(
        env!("CARGO_BIN_EXE_fuzz_controls_executable_cargo_stand_in"),
        link.as_path(),
    ) {
        panic!("copy cargo stand-in {}: {error}", link.display());
    }
    if let Err(error) = fs::set_permissions(link.as_path(), fs::Permissions::from_mode(0o755)) {
        panic!("make cargo stand-in executable {}: {error}", link.display());
    }
}

/// What:
///  `copy_executable` copies the compiled runnable binary into the fixture sidecar's bin folder.
/// Why:
///  The executable resolves its source repository from its own path as the TypeScript script does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// cpSync(builtBinary, join(repository, 'package/git-policy/cli.fuzz/bin/run_fuzz_controls'));
/// ```
pub fn copy_executable(repository: &Path) -> PathBuf {
    // What: `target` is the copied executable path below the fixture sidecar.
    // Why:  Its ancestors reach the fixture repository root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = join(repository, 'package/git-policy/cli.fuzz/bin/run_fuzz_controls');
    // ```
    let target: PathBuf = repository
        .join("package")
        .join("git-policy")
        .join("cli.fuzz")
        .join("bin")
        .join("run_fuzz_controls");
    if let Some(parent) = target.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        panic!(
            "create fixture executable folder {}: {error}",
            parent.display()
        );
    }
    // What: Copy the compiled binary bytes into the fixture path.
    // Why:  Starting this copy resolves its repository from the fixture location.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // copyFileSync(env.CARGO_BIN_EXE_run_fuzz_controls, target);
    // ```
    if let Err(error) = fs::copy(env!("CARGO_BIN_EXE_run_fuzz_controls"), target.as_path()) {
        panic!("copy runnable binary to {}: {error}", target.display());
    }
    // What: Make the copied file executable.
    // Why:  The test starts this path directly as a program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(target, 0o755);
    // ```
    if let Err(error) = fs::set_permissions(target.as_path(), fs::Permissions::from_mode(0o755)) {
        panic!(
            "make copied binary executable {}: {error}",
            target.display()
        );
    }
    return target;
}

/// What:
///  `repository_files` snapshots every fixture file except the copied executable as path and bytes.
/// Why:
///  The test proves the executable restores every planted module and leaves no new repository file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const files = new Map(collectRelativeFiles(repository).filter((path) => path !== executableRelative).map((path) => [path, readFileSync(join(repository, path))]));
/// ```
pub fn repository_files(repository: &Path) -> Vec<(String, Vec<u8>)> {
    // What: `snapshot` collects each relative path and its file bytes in sorted order.
    // Why:  Comparing before and after detects changed, removed or added files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const snapshot: [string, Buffer][] = [];
    // ```
    let mut snapshot: Vec<(String, Vec<u8>)> = Vec::<(String, Vec<u8>)>::new();
    for relative in collect_relative_files(repository) {
        if relative == "package/git-policy/cli.fuzz/bin/run_fuzz_controls" {
            // What: Skip the copied executable itself.
            // Why:  It is test machinery rather than a source the workflow restores.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        }
        // What: Read the bytes of one repository file.
        // Why:  Byte comparison catches any changed planted source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = readFileSync(join(repository, relative));
        // ```
        let bytes: Vec<u8> = match fs::read(repository.join(relative.as_str()).as_path()) {
            Ok(content) => content,
            Err(error) => panic!("read fixture file {relative}: {error}"),
        };
        snapshot.push((relative, bytes));
    }
    // What: Return the sorted file snapshot.
    // Why:  Both before and after snapshots use the same list order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return snapshot;
    // ```
    return snapshot;
}

/// What:
///  `module_edits_from_case` borrows a case's optional module edit list or an empty slice.
/// Why:
///  Most fixture cases leave the module edit list out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const moduleEdits = testCase.moduleEdits ?? [];
/// ```
pub fn module_edits_from_case(case_value: &Value) -> &[Value] {
    // What: Return the moduleEdits array when present or an empty slice.
    // Why:  The caller applies module edits only for the cases that name them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return caseValue.moduleEdits ?? [];
    // ```
    return match case_value.get("moduleEdits") {
        Some(value) => array(value),
        None => &[],
    };
}

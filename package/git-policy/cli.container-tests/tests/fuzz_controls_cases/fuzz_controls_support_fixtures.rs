//! What:
//!  Disposable fixture repository materialization,
//!  override edits and stand-in program records.
//! Why:
//!  Every planted replay builds a fresh repository copy and an inert cargo program with recorded outcomes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // write the fixture repository tree and stand-in outcome files
//! ```

use crate::fuzz_controls_support::{
    field,
    path_text,
    string,
};
use git_policy_cli_container_tests::fuzz_controls_plant::Plant;
use git_policy_cli_container_tests::fuzz_controls_plant_table::plants;
use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
use git_policy_cli_container_tests::fuzz_verification_inputs::VERIFICATION_CRATE_ENTRIES;
use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `DIRECTORY_ENTRIES` names the snapshot entry names that are folders rather than files.
/// Why:
///  The fixture repository mirrors the wrapper crate layout closely enough for the snapshot copy.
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
///  `materialize_plant_repository` writes the wrapper and verification snapshot entries,
///  cli.fuzz inputs and plant module files into a fresh fixture repository.
/// Why:
///  The copied fixture repository must hold every file the planted workflow copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // write the fixture repository tree from CRATE_ENTRIES, ownInputs and plants
/// ```
pub fn materialize_plant_repository(repository: &Path) {
    // What: Create every wrapper and verification snapshot entry file or folder placeholder.
    // Why:  The snapshot copy reads these paths from the fixture repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const crate of [...CRATE_ENTRIES, ...VERIFICATION_CRATE_ENTRIES]) for (const name of crate.names) ...
    // ```
    for crate_entry in CRATE_ENTRIES.iter().chain(VERIFICATION_CRATE_ENTRIES) {
        for name in crate_entry.names {
            // What: `target` is this snapshot entry under the fixture repository.
            // Why:  The package-relative layout matches the real repository.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const target = join(repository, 'package', crate.crateFolder, name);
            // ```
            let target: PathBuf = repository
                .join("package")
                .join(crate_entry.crate_folder)
                .join(name);
            if DIRECTORY_ENTRIES.contains(name) {
                // What: A folder entry gets a placeholder child so copying preserves the folder.
                // Why:
                //  Empty fixture directories are allowed,
                //  but a placeholder shows the copy reached inside.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // await mkdir(target, { recursive: true });
                // await writeFile(join(target, name === 'src' ? 'placeholder.rs' : 'placeholder.txt'), ...);
                // ```
                if let Err(error) = fs::create_dir_all(target.as_path()) {
                    panic!("create fixture folder {}: {error}", target.display());
                }
                let placeholder_name: &str = if *name == "src" {
                    "placeholder.rs"
                } else {
                    "placeholder.txt"
                };
                let placeholder: PathBuf = target.join(placeholder_name);
                let relative_target: String =
                    path_text(target.strip_prefix(repository).unwrap_or(target.as_path()));
                if let Err(error) = fs::write(
                    placeholder.as_path(),
                    format!("fixture:{relative_target}\n"),
                ) {
                    panic!(
                        "write fixture placeholder {}: {error}",
                        placeholder.display()
                    );
                }
            } else {
                // What: A file entry gets deterministic placeholder text.
                // Why:  The copy only needs the file to exist.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // await mkdir(dirname(target), { recursive: true });
                // await writeFile(target, `fixture:${relative(repository, target)}\n`);
                // ```
                if let Some(parent) = target.parent()
                    && let Err(error) = fs::create_dir_all(parent)
                {
                    panic!("create fixture parent {}: {error}", parent.display());
                }
                let relative_target: String =
                    path_text(target.strip_prefix(repository).unwrap_or(target.as_path()));
                if let Err(error) =
                    fs::write(target.as_path(), format!("fixture:{relative_target}\n"))
                {
                    panic!("write fixture file {}: {error}", target.display());
                }
            }
        }
    }
    // What: Group every plant edit source text by crate and module.
    // Why:  Each module file must hold each plant's `from` text exactly once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const moduleSources = new Map();
    // ```
    let table: Vec<Plant> = plants();
    let mut grouped: Vec<(String, String, Vec<String>)> =
        Vec::<(String, String, Vec<String>)>::new();
    for plant in &table {
        let mut found: Option<usize> = None;
        for (index, group) in grouped.iter().enumerate() {
            if group.0 == plant.crate_name && group.1 == plant.module {
                found = Some(index);
                break;
            }
        }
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
    // What: Write each grouped module source file into the fixture crate's src folder.
    // Why:  The planted finder locates it by crate folder and file name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [key, texts] of moduleSources) await writeFile(join(repository, crate, 'src', module + '.rs'), body);
    // ```
    for (crate_name, module, texts) in &grouped {
        let body: String = format!("// Fixture module for {module}\n{}\n", texts.join("\n"));
        let file: PathBuf = repository
            .join(crate_name)
            .join("src")
            .join(format!("{module}.rs"));
        if let Some(parent) = file.parent()
            && let Err(error) = fs::create_dir_all(parent)
        {
            panic!("create module folder {}: {error}", parent.display());
        }
        if let Err(error) = fs::write(file.as_path(), body.as_bytes()) {
            panic!("write module file {}: {error}", file.display());
        }
    }
    // What: Write the five own cli.fuzz inputs below the fixture repository.
    // Why:  The planted copy brings the sidecar manifest,
    //  lock,
    //  source,
    //  targets and seed into the fresh root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(join(repository, 'package/git-policy/cli.fuzz/Cargo.toml'), ...);
    // ```
    crate::recorded_wrapper_crates::declare_recorded_crates(&repository.join("package"));
    // What: Add the waits-logs-and-checksums crate to the made-up wrapper manifest and its placeholder manifest and lock.
    // Why:  One plant edits the worktree_copy_owner module of that crate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await appendFile(join(repository, 'package/git-policy/cli/Cargo.toml'), '[target.\'cfg(unix)\'.dependencies.waits-logs-and-checksums]\npath = "../../waits-logs-and-checksums/core-rust"\n');
    // ```
    let wrapper_manifest: PathBuf = repository
        .join("package")
        .join("git-policy")
        .join("cli")
        .join("Cargo.toml");
    let manifest_text: String =
        fs::read_to_string(wrapper_manifest.as_path()).expect("fixture wrapper manifest reads");
    let waits_dependency: &str = "[target.'cfg(unix)'.dependencies.waits-logs-and-checksums]\npath = \"../../waits-logs-and-checksums/core-rust\"\n";
    let manifest_with_waits: String = format!("{manifest_text}{waits_dependency}");
    if let Err(error) = fs::write(wrapper_manifest.as_path(), manifest_with_waits.as_bytes()) {
        panic!(
            "write fixture wrapper manifest {}: {error}",
            wrapper_manifest.display()
        );
    }
    let waits_crate: PathBuf = repository
        .join("package")
        .join("waits-logs-and-checksums")
        .join("core-rust");
    let waits_src: PathBuf = waits_crate.join("src");
    if let Err(error) = fs::create_dir_all(waits_src.as_path()) {
        panic!(
            "create fixture waits crate src {}: {error}",
            waits_src.display()
        );
    }
    for (name, text) in [
        (
            "Cargo.toml",
            "fixture:package/waits-logs-and-checksums/core-rust/Cargo.toml\n",
        ),
        (
            "Cargo.lock",
            "fixture:package/waits-logs-and-checksums/core-rust/Cargo.lock\n",
        ),
    ] {
        let target: PathBuf = waits_crate.join(name);
        if let Err(error) = fs::write(target.as_path(), text.as_bytes()) {
            panic!("write fixture waits file {}: {error}", target.display());
        }
    }
    let inputs: [(&str, &str); 5] = [
        ("Cargo.toml", "fixture cli.fuzz manifest\n"),
        ("Cargo.lock", "fixture cli.fuzz lock\n"),
        ("src/lib.rs", "// fixture cli.fuzz source\n"),
        ("fuzz_targets/placeholder.rs", "// fixture fuzz target\n"),
        ("seed/placeholder.txt", "fixture seed\n"),
    ];
    for (relative, text) in inputs {
        let target: PathBuf = repository
            .join("package")
            .join("git-policy")
            .join("cli.fuzz")
            .join(relative);
        if let Some(parent) = target.parent()
            && let Err(error) = fs::create_dir_all(parent)
        {
            panic!("create input folder {}: {error}", parent.display());
        }
        if let Err(error) = fs::write(target.as_path(), text.as_bytes()) {
            panic!("write input file {}: {error}", target.display());
        }
    }
}

/// What:
///  `apply_overrides` changes one fixture module source for a rejected planted case.
///  `remove` deletes one plant's source text and `duplicate` appends one more copy.
/// Why:
///  The captured mismatch cases must see the same match count in the replay repository.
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
        let plant_index: usize = match field(override_value, "plantIndex").as_u64() {
            Some(index) => index as usize,
            None => panic!("plantIndex is a number: {override_value}"),
        };
        let mode: &str = string(field(override_value, "mode"));
        let plant: &Plant = &table[plant_index];
        for edit in plant.edits {
            let file: PathBuf = repository
                .join(plant.crate_name)
                .join("src")
                .join(format!("{}.rs", plant.module));
            let original: String = match fs::read_to_string(file.as_path()) {
                Ok(text) => text,
                Err(error) => panic!("read override module {}: {error}", file.display()),
            };
            let changed: String = if mode == "remove" {
                // What: Remove every copy of this plant's source text.
                // Why:  The planted edit then matches zero times.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // original.split(edit.from).join('');
                // ```
                original.split(edit.from).collect::<Vec<&str>>().join("")
            } else if mode == "duplicate" {
                // What: Append one extra copy of this plant's source text.
                // Why:  The planted edit then matches twice.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // `${original}${edit.from}\n`;
                // ```
                format!("{original}{}\n", edit.from)
            } else {
                panic!("unknown override mode {mode}");
            };
            if let Err(error) = fs::write(file.as_path(), changed.as_bytes()) {
                panic!("write override module {}: {error}", file.display());
            }
        }
    }
}

/// What:
///  `write_stand_in` creates one case's stand-in cargo directory and outcome list.
/// Why:
///  The shared supervisor runs this native stand-in program,
///  which reads the outcomes and records the invocation beside itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(join(programDir, 'outcomes.json'), JSON.stringify(outcomes));
/// await symlink(standInBinary, join(programDir, 'cargo'));
/// ```
pub fn write_stand_in(
    program_directory: &Path,
    outcomes: &Value,
) -> PathBuf {
    if let Err(error) = fs::create_dir_all(program_directory) {
        panic!(
            "create stand-in folder {}: {error}",
            program_directory.display()
        );
    }
    let outcomes_path: PathBuf = program_directory.join("outcomes.json");
    let outcomes_text: String = match serde_json::to_string(outcomes) {
        Ok(text) => text,
        Err(error) => panic!("serialize outcomes: {error}"),
    };
    if let Err(error) = fs::write(outcomes_path.as_path(), outcomes_text.as_bytes()) {
        panic!("write outcomes file {}: {error}", outcomes_path.display());
    }
    let program: PathBuf = program_directory.join("cargo");
    if let Err(error) = std::os::unix::fs::symlink(
        env!("CARGO_BIN_EXE_fuzz_controls_cargo_stand_in"),
        program.as_path(),
    ) {
        panic!("create stand-in link {}: {error}", program.display());
    }
    return program;
}

/// What:
///  `read_invocations` parses every recorded invocation line from a stand-in folder.
/// Why:
///  The replay compares arguments,
///  cwd,
///  CARGO_TARGET_DIR and copied inputs with the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await readFile(join(programDir, 'invocations.jsonl'), 'utf8')).trim().split('\n').map(JSON.parse);
/// ```
pub fn read_invocations(program_directory: &Path) -> Vec<Value> {
    let path: PathBuf = program_directory.join("invocations.jsonl");
    let text: String = match fs::read_to_string(path.as_path()) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::<Value>::new(),
        Err(error) => panic!("read invocation log {}: {error}", path.display()),
    };
    let mut lines: Vec<Value> = Vec::<Value>::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        lines.push(match serde_json::from_str(line) {
            Ok(value) => value,
            Err(error) => panic!("parse invocation line {line}: {error}"),
        });
    }
    return lines;
}

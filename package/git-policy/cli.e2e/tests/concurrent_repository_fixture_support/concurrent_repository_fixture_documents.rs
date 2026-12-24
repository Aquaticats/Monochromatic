//! What:
//!  Readers and normalization helpers for the concurrent repository reference corpus.
//! Why:
//!  Tests build repository options from captured rows and compare normalized
//!  answers with the committed TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixtures = await readFile('fixtures/concurrent-repository/repository_setup.json');
//! ```

/// Import the repository option and model types built from captured rows.
/// What:
///     `RepositoryOptions`,
/// `SeedFile`,
/// `RepositoryHooks`,
/// `RepositoryHookMode` and `RepositoryWorktree` are the port's public option records.
/// Why:
///     Fixture rows construct the same option value a scenario passes to creation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepositoryOptions } from './repository-model-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_repository_model::{
    RepositoryHookMode,
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    SeedFile,
};

/// Import the typed hook event parser.
/// What:
///     `HookEvent::from_word` turns captured Git event words into the closed event set.
/// Why:
///     Repository options install config hooks from typed events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HookEvent } from './hook-program-fixture.ts';
/// ```
use git_policy_cli_e2e::commit_helper_hook_program::HookEvent;

/// Import the installed helper file name constants used to map capture names.
/// What:
///     These three constants name the Rust helper executables installed in a scenario tools directory.
/// Why:
///     The TypeScript capture records its three `.cjs` names and the port keeps the same relative layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = { hook: 'e2e-hook.cjs', editor: 'holding-editor.cjs', scriptedEditor: 'scripted-editor.cjs' };
/// ```
use git_policy_cli_e2e::commit_helper_hook_program::{
    HOLDING_EDITOR_FILE_NAME,
    HOOK_PROGRAM_FILE_NAME,
    SCRIPTED_EDITOR_FILE_NAME,
};

/// Import filesystem helpers for temporary fixture roots.
/// What:
///     `std::fs` creates parent directories for disposable fixture roots.
/// Why:
///     Directory creation must happen before a temp directory can be made inside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a fixture root and `PathBuf` owns the root stored in a fixture handle.
/// Why:
///     Text normalization takes the borrowed root and the handle owns its path until drop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the temporary directory builder.
/// What:
///     `tempfile::Builder` makes a uniquely named disposable directory in a chosen parent.
/// Why:
///     Fixture roots live under the account agent scratch tree and disappear when tests drop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await using parent = await mkdtempDisposable(...);
/// ```
use tempfile::TempDir;

/// Import the JSON value type used for captured rows.
/// What:
///     `Value` is any parsed JSON value,
///     with `Object`,
///     `Array`,
///     `String`,
///     `Number`,
///     `Bool` and `Null` as its variants.
/// Why:
///     Captured fixtures are parsed without generated structs so every row kind is read uniformly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const document = JSON.parse(text);
/// ```
use serde_json::Value;

/// What:
///  A disposable fixture root whose path matches the signing-key profile shape.
/// Why:
///  The parent temporary directory is kept alive and removed on drop,
///  while the root itself sits two named directories below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parent = await mkdtempDisposable(...);
/// const root = join(parent.path, 'process-1', 'native-unit-1-commit-preparation-gitdir-signing');
/// ```
pub struct DisposableFixtureRoot {
    /// What:
    /// owning temporary handle removed when the fixture ends.
    /// Why:
    ///  `_parent` keeps the directory alive while tests use `root`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// using parent = await mkdtempDisposable(...);
    /// ```
    _parent: TempDir,
    /// What:
    /// scenario root directory inside the disposable parent.
    /// Why:
    ///  tests pass this borrowed-owned path to production creation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const root = join(parent.path, 'process-1', 'native-unit-1-commit-preparation-gitdir-signing');
    /// ```
    pub root: PathBuf,
}

/// What:
///  Create one disposable scenario root under the account's agent scratch tree.
/// Why:
///  The workstation `ssh-keygen` profile allows keys only under a path of this shape,
///  and the build directory shape would be denied on this host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parent = await mkdtempDisposable(join(homedir(), 'temp/agent', 'concurrent-repository-fixture-'));
/// const root = join(parent.path, 'process-1', 'native-unit-1-commit-preparation-gitdir-signing');
/// ```
pub fn fresh_fixture_root() -> DisposableFixtureRoot {
    // What: choose the agent scratch parent when HOME is present,
    //       otherwise the build test scratch directory.
    // Why:  this host's signing profile names the scratch tree,
    //       and other hosts still have a disposable location.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = process.env.HOME ? join(process.env.HOME, 'temp/agent') : CARGO_TARGET_TMPDIR;
    // ```
    let base: PathBuf = match std::env::var_os("HOME") {
        Some(home) => PathBuf::from(home).join("temp").join("agent"),
        None => PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("tmp"),
    };
    fs::create_dir_all(&base).expect("the agent scratch parent is made");
    let parent: TempDir = tempfile::Builder::new()
        .prefix("concurrent-repository-fixture-")
        .tempdir_in(&base)
        .expect("the disposable fixture parent is made");
    let root: PathBuf = parent
        .path()
        .join("process-1")
        .join("native-unit-1-commit-preparation-gitdir-signing");
    fs::create_dir_all(&root).expect("the disposable scenario root is made");
    return DisposableFixtureRoot {
        _parent: parent,
        root,
    };
}

/// What:
///  Parse the repository setup reference document.
/// Why:
///  All accepted and rejected setup cases come from this committed oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const document = JSON.parse(await readFile('repository_setup.json'));
/// ```
pub fn repository_setup_document() -> Value {
    return serde_json::from_str(include_str!(
        "../../fixtures/concurrent-repository/repository_setup.json"
    ))
    .expect("the repository setup fixture is JSON");
}

/// What:
///  Parse the real Git reference document.
/// Why:
///  Real Git stdout,
///  failures and config writes are compared with this committed oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const document = JSON.parse(await readFile('real_git.json'));
/// ```
pub fn real_git_document() -> Value {
    return serde_json::from_str(include_str!(
        "../../fixtures/concurrent-repository/real_git.json"
    ))
    .expect("the real Git fixture is JSON");
}

/// What:
///  Parse the wrapper selection reference document.
/// Why:
///  Parse and ELF verification rows come from this committed oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const document = JSON.parse(await readFile('wrapper_selection.json'));
/// ```
pub fn wrapper_selection_document() -> Value {
    return serde_json::from_str(include_str!(
        "../../fixtures/concurrent-repository/wrapper_selection.json"
    ))
    .expect("the wrapper selection fixture is JSON");
}

/// What:
///  Borrow the `cases` array of a fixture document.
/// Why:
///  Both setup and real Git fixtures hold named cases under that key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cases = document.cases;
/// ```
pub fn cases_of(document: &Value) -> &Vec<Value> {
    return document["cases"].as_array().expect("cases is an array");
}

/// What:
///  Find one named case in a fixture document.
/// Why:
///  Named rejected and accepted cases are addressed by their captured name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const row = cases.find((item) => item.name === name);
/// ```
pub fn case_named<'a>(
    cases: &'a [Value],
    name: &str,
) -> &'a Value {
    return cases
        .iter()
        .find(|item| return item["name"].as_str() == Some(name))
        .expect("the named fixture case exists");
}

/// What:
///  Read a JSON array of strings as an owned string list.
/// Why:
///  Hook events,
///  config rows and ref lists share this shape in fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = value.map(String);
/// ```
pub fn string_list(value: &Value) -> Vec<String> {
    return value
        .as_array()
        .expect("the fixture value is an array")
        .iter()
        .map(|item| {
            return item
                .as_str()
                .expect("the array item is a string")
                .to_owned();
        })
        .collect();
}

/// What:
///  Decode one Node Buffer wire object into exact bytes.
/// Why:
///  Seed files are captured with the Buffer JSON shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(value.data)
/// ```
fn buffer_bytes(value: &Value) -> Vec<u8> {
    assert_eq!(
        value["type"].as_str(),
        Some("Buffer"),
        "captured bytes are a Buffer object"
    );
    return value["data"]
        .as_array()
        .expect("Buffer data is an array")
        .iter()
        .map(|item| {
            return u8::try_from(item.as_u64().expect("byte is an integer"))
                .expect("byte fits in u8");
        })
        .collect();
}

/// What:
///  Build repository options from one captured repository case.
/// Why:
///  Setup tests feed the exact captured option set into production creation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const options: RepositoryOptions = { worktree, hooks, hookEvents, ... };
/// ```
pub fn options_from_case(case: &Value) -> RepositoryOptions {
    let options: &Value = &case["repository"]["options"];
    // What: parse the worktree variant from its captured word.
    // Why:  creation branches on main or linked worktree shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = options.worktree as 'linked' | 'main';
    // ```
    let worktree: RepositoryWorktree =
        RepositoryWorktree::from_word(options["worktree"].as_str().expect("worktree word"))
            .expect("the captured worktree word is known");
    // What: parse the hooks source variant from its captured word.
    // Why:  creation installs config hooks only when the word is `config`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hooks = options.hooks as 'config' | 'none';
    // ```
    let hooks: RepositoryHooks =
        RepositoryHooks::from_word(options["hooks"].as_str().expect("hooks word"))
            .expect("the captured hooks word is known");
    // What: parse hook events into the closed event set.
    // Why:  config hook rows need typed event words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hookEvents = options.hookEvents as HookEvent[];
    // ```
    let hook_events: Vec<HookEvent> = string_list(&options["hookEvents"])
        .iter()
        .map(|word| {
            return HookEvent::from_word(word).expect("the captured hook event is known");
        })
        .collect();
    // What: read the optional lint-staged hook mode.
    // Why:  only the exact word enables its environment variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hookMode = options.hookMode === 'lint-staged' ? 'lint-staged' : undefined;
    // ```
    let hook_mode: Option<RepositoryHookMode> = match options["hookMode"].as_str() {
        Some("lint-staged") => Some(RepositoryHookMode::LintStaged),
        Some(other) => panic!("unexpected captured hook mode {other}"),
        None => None,
    };
    // What: read the optional editor trailer and after-commit record flags.
    // Why:  null in the capture represents an absent optional TypeScript field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const editorTrailer = options.editorTrailer ?? undefined;
    // ```
    let editor_trailer: Option<bool> = match &options["editorTrailer"] {
        Value::Bool(flag) => Some(*flag),
        _ => None,
    };
    let after_commit_records: Option<bool> = match &options["afterCommitRecords"] {
        Value::Bool(flag) => Some(*flag),
        _ => None,
    };
    // What: read seed file paths and exact bytes from the captured rows.
    // Why:  the seed commit must contain the same nested files and binary bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seedFiles = options.seedFiles.map((file) => ({ path: file.path, bytes: Buffer.from(file.bytes.data) }));
    // ```
    let seed_files: Vec<SeedFile> = options["seedFiles"]
        .as_array()
        .expect("seed files is an array")
        .iter()
        .map(|file| {
            return SeedFile {
                path: file["path"]
                    .as_str()
                    .expect("seed path is a string")
                    .to_owned(),
                bytes: buffer_bytes(&file["bytes"]),
            };
        })
        .collect();
    return RepositoryOptions {
        worktree,
        hooks,
        hook_events,
        hook_mode,
        signing: options["signing"].as_bool().expect("signing flag"),
        editor_trailer,
        after_commit_records,
        seed_files,
    };
}

/// What:
///  Replace one case root path with `<root>` in captured text.
/// Why:
///  The capture ran in a different disposable root,
///  and only the root prefix varies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(root).join('<root>')
/// ```
pub fn normalize_text(
    text: &str,
    root: &Path,
) -> String {
    let raw: String = root.to_string_lossy().into_owned();
    let canonical: String = fs::canonicalize(root)
        .map(|path| return path.to_string_lossy().into_owned())
        .unwrap_or_else(|_| return raw.clone());
    let first: String = text.replace(&raw, "<root>");
    if canonical == raw {
        return first;
    }
    return first.replace(&canonical, "<root>");
}

/// What:
///  Replace a generated public key's base64 token with `<base64>`.
/// Why:
///  Key generation is random,
///  and the fixture records only the allowed-signers line shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// raw.replace(/ssh-ed25519 [A-Za-z0-9+/=]+/, 'ssh-ed25519 <base64>')
/// ```
pub fn normalize_allowed_signers(text: &str) -> String {
    // What: find the algorithm prefix in the allowed-signers line.
    // Why:  only the base64 token after it varies with the generated key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = text.indexOf('ssh-ed25519 ');
    // ```
    let marker: &str = "ssh-ed25519 ";
    let Some(start) = text.find(marker) else {
        return text.to_owned();
    };
    let token_start: usize = start + marker.len();
    let rest: &str = &text[token_start..];
    let token_length: usize = rest
        .find(|character: char| return character.is_whitespace())
        .unwrap_or(rest.len());
    let prefix: &str = &text[..token_start];
    let suffix: &str = &rest[token_length..];
    return format!("{prefix}<base64>{suffix}");
}

/// What:
///  Map the TypeScript installed helper names to the port's native helper names.
/// Why:
///  The capture records `.cjs` names while the port installs native executables with the same layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll('e2e-hook.cjs', HOOK_PROGRAM_FILE_NAME).replaceAll('holding-editor.cjs', HOLDING_EDITOR_FILE_NAME).replaceAll('scripted-editor.cjs', SCRIPTED_EDITOR_FILE_NAME)
/// ```
pub fn normalize_tool_names(text: &str) -> String {
    let first: String = text.replace("e2e-hook.cjs", HOOK_PROGRAM_FILE_NAME);
    let second: String = first.replace("holding-editor.cjs", HOLDING_EDITOR_FILE_NAME);
    return second.replace("scripted-editor.cjs", SCRIPTED_EDITOR_FILE_NAME);
}

/// What:
///  Normalize helper names inside every string of one JSON value.
/// Why:
///  Captured repository paths,
///  config rows and environments mention the installed tool names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const walk = (value) => typeof value === 'string' ? normalizeToolNames(value) : ...;
/// ```
pub fn normalize_tool_names_in_value(value: &mut Value) {
    match value {
        Value::String(text) => {
            let replaced: String = normalize_tool_names(text);
            *text = replaced;
            return;
        }
        Value::Array(items) => {
            for item in items {
                normalize_tool_names_in_value(item);
            }
            return;
        }
        Value::Object(entries) => {
            for (_, item) in entries.iter_mut() {
                normalize_tool_names_in_value(item);
            }
            return;
        }
        _ => return,
    }
}

//! What:
//!  Builds the normalized repository fact document for one ready repository.
//! Why:
//!  Setup tests compare one whole normalized document with each captured TypeScript case so every path,
//!  environment,
//!  config row,
//!  tree entry and Git fact stays pinned to the oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // inspectRepository from the capture driver
//! ```

/// Import the disposable command harness.
/// What:
///     `DisposableCommandHarness` runs the inspection Git queries.
/// Why:
///     Query execution crosses the same command boundary as setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DisposableCommandHarness } from './disposable-command-harness.ts';
/// ```
use super::concurrent_repository_command_harness::DisposableCommandHarness;

/// Import fixture normalization helpers.
/// What:
///     `normalize_allowed_signers` and `normalize_text` normalize only variable capture fields.
/// Why:
///     The fact document obeys the normalization limits in the fixture README.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { normalizeAllowedSigners, normalizeText } from './fixture-documents.ts';
/// ```
use super::concurrent_repository_fixture_documents::{
    normalize_allowed_signers,
    normalize_text,
};

/// Import filesystem JSON helpers.
/// What:
///     `environment_value`,
/// `file_rows_under`,
/// `options_value`,
/// `text_value`,
///     `walk_entries`,
/// `walk_row_values` and `buffer_wire` build the fact entries.
/// Why:
///     The view combines those independent helpers with Git queries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from './repository-inspection-files.ts';
/// ```
use super::concurrent_repository_inspection_files::{
    buffer_wire,
    environment_value,
    file_rows_under,
    options_value,
    text_value,
    walk_entries,
    walk_row_values,
};

/// Import Git fact collection.
/// What:
///     `git_answer` reads local config rows and `git_facts` collects status,
///     refs and directory facts.
/// Why:
///     Those observations come from real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gitAnswer, gitFacts } from './repository-inspection-git.ts';
/// ```
use super::concurrent_repository_inspection_git::{
    git_answer,
    git_facts,
};

/// Import the repository model and path text helper.
/// What:
///     `RepositoryWorktree`,
/// `ScenarioRepository` and `path_text` are the production records read here.
/// Why:
///     The fact document reads only fields of the returned repository handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-model-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_repository_model::{
    RepositoryWorktree,
    ScenarioRepository,
    path_text,
};

/// Import filesystem helpers for allowed-signers and signing key facts.
/// What:
///     `std::fs` reads signing files and metadata.
/// Why:
///     Signing facts record existence and allowed-signers shape without key bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstat, readFile } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the sorted environment map type.
/// What:
///     `BTreeMap` holds string entries in sorted order,
///     with `HashMap` and `Vec` as siblings.
/// Why:
///     Environment values are normalized before serialization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(entries)
/// ```
use std::collections::BTreeMap;

/// Import borrowed and owned path types.
/// What:
///     `Path` borrows the fixture root and `PathBuf` owns the main repository path.
/// Why:
///     The view normalizes paths relative to the supplied root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import JSON object and value types.
/// What:
///     `Map` and `Value` construct the fact document.
/// Why:
///     One whole JSON value is compared with each captured fixture case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const document = { ... };
/// ```
use serde_json::{
    Map,
    Value,
};

/// What:
///  Convert a Rust path into normalized captured text.
/// Why:
///  Every path in the fact document replaces the fixture root with `<root>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalizeText(String(path), root)
/// ```
fn normalized_path(
    path: &Path,
    root: &Path,
) -> String {
    return normalize_text(&path_text(path), root);
}

/// What:
///  Serialize one complete environment with the root path replaced.
/// Why:
///  Every captured environment value names paths under the disposable scenario root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(Object.entries(env).map(([key, value]) => [key, normalizeText(value, root)]))
/// ```
fn normalized_environment(
    environment: &BTreeMap<String, String>,
    root: &Path,
) -> Value {
    let mut normalized: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in environment {
        normalized.insert(name.clone(), normalize_text(value, root));
    }
    return environment_value(&normalized);
}

/// What:
///  Build the complete normalized fact document for one ready repository.
/// Why:
///  One comparison per accepted case checks every observation the capture took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = { repository, bindCalls, localConfig, ... };
/// ```
pub async fn captured_repository_view(
    harness: &DisposableCommandHarness,
    repository: &ScenarioRepository,
    root: &Path,
    bind_calls: &[PathBuf],
) -> Value {
    // What: build the repository object with every captured field name.
    // Why:  repository facts must match the TypeScript handle field by field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repository = { root, worktree, commonDir, gitDir, ... };
    // ```
    let mut repository_entry: Map<String, Value> = Map::new();
    repository_entry.insert(
        "root".to_owned(),
        text_value(&normalized_path(&repository.root, root)),
    );
    repository_entry.insert(
        "worktree".to_owned(),
        text_value(&normalized_path(&repository.worktree, root)),
    );
    repository_entry.insert(
        "commonDir".to_owned(),
        text_value(&normalized_path(&repository.common_dir, root)),
    );
    repository_entry.insert(
        "gitDir".to_owned(),
        text_value(&normalized_path(&repository.git_dir, root)),
    );
    repository_entry.insert(
        "remote".to_owned(),
        text_value(&normalized_path(&repository.remote, root)),
    );
    repository_entry.insert("branch".to_owned(), text_value(&repository.branch));
    repository_entry.insert(
        "realGit".to_owned(),
        text_value(&normalized_path(&repository.real_git, root)),
    );
    repository_entry.insert(
        "markerDir".to_owned(),
        text_value(&normalized_path(&repository.marker_dir, root)),
    );
    repository_entry.insert(
        "logDir".to_owned(),
        text_value(&normalized_path(&repository.log_dir, root)),
    );
    repository_entry.insert(
        "editorProgram".to_owned(),
        text_value(&normalized_path(&repository.editor_program, root)),
    );
    repository_entry.insert(
        "scriptedEditorProgram".to_owned(),
        text_value(&normalized_path(&repository.scripted_editor_program, root)),
    );
    repository_entry.insert(
        "serviceRuntime".to_owned(),
        text_value(&normalized_path(&repository.service.runtime, root)),
    );
    repository_entry.insert(
        "wrapperEnv".to_owned(),
        normalized_environment(&repository.wrapper_env, root),
    );
    repository_entry.insert(
        "realEnv".to_owned(),
        normalized_environment(&repository.real_env, root),
    );
    repository_entry.insert("options".to_owned(), options_value(&repository.options));
    // What: record the service bind calls normalized under the root.
    // Why:  the service must bind the worktree's own Git directory once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bindCalls = bindCalls.map((call) => ({ gitDir: normalizePath(call.gitDir) }));
    // ```
    let bind_values: Vec<Value> = bind_calls
        .iter()
        .map(|git_dir| {
            let mut call: Map<String, Value> = Map::new();
            call.insert(
                "gitDir".to_owned(),
                text_value(&normalized_path(git_dir, root)),
            );
            return Value::Object(call);
        })
        .collect();
    // What: read local config rows sorted by text.
    // Why:  Git writes config sequentially and the capture sorts rows for stability.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const localConfig = requireGit(['config', '--local', '--list'], worktree, env).split('\n').filter(Boolean).map(normalize).sort();
    // ```
    let config_text: String = git_answer(
        harness,
        repository,
        &["config", "--local", "--list"],
        &repository.worktree,
    )
    .await;
    let mut config_rows: Vec<String> = config_text
        .lines()
        .filter(|line| return !line.is_empty())
        .map(|line| return normalize_text(line, root))
        .collect();
    config_rows.sort();
    let config_values: Vec<Value> = config_rows
        .iter()
        .map(|line| return text_value(line))
        .collect();
    // What: read allowed-signers content when signing created it.
    // Why:  only the generated base64 token varies between runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allowedSigners = raw.replace(/ssh-ed25519 [A-Za-z0-9+/=]+/, 'ssh-ed25519 <base64>');
    // ```
    let allowed_signers: Value = match fs::read_to_string(root.join("allowed-signers")) {
        Ok(raw) => text_value(&normalize_allowed_signers(&raw)),
        Err(_) => Value::Null,
    };
    // What: record signing key presence and size without recording key bytes.
    // Why:  private key bytes are random and never part of the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // signingKeyFiles['signing-key'] = { kind: 'file', sizeNonZero: true };
    // ```
    let mut signing_keys: Map<String, Value> = Map::new();
    for key_name in ["signing-key", "signing-key.pub"] {
        let key_value: Value = match fs::symlink_metadata(root.join(key_name)) {
            Ok(metadata) => {
                let mut row: Map<String, Value> = Map::new();
                row.insert(
                    "kind".to_owned(),
                    text_value(if metadata.is_file() { "file" } else { "other" }),
                );
                row.insert("sizeNonZero".to_owned(), Value::Bool(metadata.len() > 0));
                Value::Object(row)
            }
            Err(_) => Value::Null,
        };
        signing_keys.insert(key_name.to_owned(), key_value);
    }
    // What: walk the root excluding Git internals and tools implementation files.
    // Why:  the tree pins the directory layout and seed paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tree = await walk(root, new Set(['.git', 'remote.git', 'tools', 'signing-key', 'signing-key.pub', 'allowed-signers']));
    // ```
    let excluded: [&str; 6] = [
        ".git",
        "remote.git",
        "tools",
        "signing-key",
        "signing-key.pub",
        "allowed-signers",
    ];
    let mut tree_rows: Vec<(String, String)> = Vec::new();
    walk_entries(root, root, &excluded, &mut tree_rows);
    // What: list non-directory entries of the worktree where commands run.
    // Why:  captured worktree files pin the checked-out seed content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktreeFiles = (await walk(worktree, new Set(['.git']))).filter((row) => row.kind !== 'directory');
    // ```
    let mut worktree_rows: Vec<(String, String)> = Vec::new();
    walk_entries(
        &repository.worktree,
        &repository.worktree,
        &[".git"],
        &mut worktree_rows,
    );
    worktree_rows.retain(|(_, kind)| return kind != "directory");
    // What: list main repository files when the worktree under test is linked.
    // Why:  the TypeScript capture records mainFiles only for linked scenarios.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mainFiles = repo.worktree === join(root, 'repo') ? [] : (await walk(join(root, 'repo'), new Set(['.git']))).filter((row) => row.kind !== 'directory');
    // ```
    let main_directory: PathBuf = root.join("repo");
    let mut main_rows: Vec<(String, String)> = Vec::new();
    if repository.options.worktree == RepositoryWorktree::Linked {
        walk_entries(&main_directory, &main_directory, &[".git"], &mut main_rows);
        main_rows.retain(|(_, kind)| return kind != "directory");
    }
    // What: read exact seed file bytes from the main and optional linked worktrees.
    // Why:  the seed commit and linked checkout must carry identical seed bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await walkSeed(join(root, 'repo')); if (linked) await walkSeed(join(root, 'linked'));
    // ```
    let mut seed_files: Vec<(String, Vec<u8>)> = file_rows_under(&main_directory);
    if repository.options.worktree == RepositoryWorktree::Linked {
        seed_files.extend(file_rows_under(&root.join("linked")));
    }
    let seed_values: Vec<Value> = seed_files
        .iter()
        .map(|(path, bytes)| {
            let mut row: Map<String, Value> = Map::new();
            row.insert("path".to_owned(), text_value(path));
            row.insert("bytes".to_owned(), buffer_wire(bytes));
            return Value::Object(row);
        })
        .collect();
    // What: gather Git status,
    //       refs,
    //       upstream,
    //       message,
    //       directory reports and worktree list through real Git.
    // Why:  those facts prove branch,
    //       seed commit and linked worktree state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const facts = await gitFacts(harness, repository, root);
    // ```
    let facts: Map<String, Value> = git_facts(harness, repository, root).await;
    // What: assemble the fact document with the captured top-level key names.
    // Why:  tests remove only the few capture-only keys before one whole comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { repository, bindCalls, localConfig, allowedSigners, signingKeyFiles, tree, worktreeFiles, mainFiles, seedWorktreeFiles, ...facts };
    // ```
    let mut document: Map<String, Value> = Map::new();
    document.insert("repository".to_owned(), Value::Object(repository_entry));
    document.insert("bindCalls".to_owned(), Value::Array(bind_values));
    document.insert("localConfig".to_owned(), Value::Array(config_values));
    document.insert("allowedSigners".to_owned(), allowed_signers);
    document.insert("signingKeyFiles".to_owned(), Value::Object(signing_keys));
    document.insert("tree".to_owned(), Value::Array(walk_row_values(&tree_rows)));
    document.insert(
        "worktreeFiles".to_owned(),
        Value::Array(walk_row_values(&worktree_rows)),
    );
    document.insert(
        "mainFiles".to_owned(),
        Value::Array(walk_row_values(&main_rows)),
    );
    document.insert("seedWorktreeFiles".to_owned(), Value::Array(seed_values));
    for (name, fact) in facts {
        document.insert(name, fact);
    }
    return Value::Object(document);
}

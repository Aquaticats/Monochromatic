//! What:
//!  Controls that every file of another package a Git program test reads reaches the gate container.
//! Why:
//!  The gate snapshot lacked chromapm's sample exchange files and 24 wrapper tests failed in the night;
//!  one reading of the wrapper's test sources against the snapshot names the next missing file before `main`.

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the repository root lookup.
/// What:
///  `repository_root` finds the checkout root from this crate's manifest folder.
/// Why:
///  The test reads the wrapper's sources and the snapshot entries from the real tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositoryRoot } from './container-image-base-image-constants.ts';
/// ```
use git_policy_cli_container_tests::container_image_base_image_constants::repository_root;
/// Import the image root folder name.
/// What:
///  `IMAGE_ROOT_DIRECTORY` is the context folder whose contents the Containerfile copies to `/work`.
/// Why:
///  A package folder outside the path crates travels at its repository path below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { imageRootDirectory } from './container-image-containerfile.ts';
/// ```
use git_policy_cli_container_tests::container_image_containerfile::IMAGE_ROOT_DIRECTORY;
/// Import the gate source snapshot copy.
/// What:
///  `copy_source_snapshot` copies the wrapper crates and the repository files the gate tests read.
/// Why:
///  The test checks the real snapshot output without a container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copySourceSnapshot } from './source-snapshot-test-tree.ts';
/// ```
use git_policy_cli_container_tests::source_snapshot_test_tree::copy_source_snapshot;
/// Import the ordered map type for reads keyed by repository path.
/// What:
///  `BTreeMap` keeps keys sorted and unique (its siblings `HashMap` keeps no order and `Vec` keeps duplicates).
/// Why:
///  Each missing file is reported once with its reading test files in sorted order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reads = Map<string, Set<string>>;
/// ```
use std::collections::BTreeMap;
/// Import the ordered set type for the source files of one read.
/// What:
///  `BTreeSet` keeps strings sorted and unique (its siblings `HashSet` keeps no order and `Vec` keeps duplicates).
/// Why:
///  One file read by two lines of one test is listed once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sources = Set<string>;
/// ```
use std::collections::BTreeSet;
/// Import filesystem reads and folder listing.
/// What:
///  `fs` reads source files and lists the source folders (its sibling `tokio::fs` is asynchronous).
/// Why:
///  The test walks the wrapper's test sources and reads each one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, readdirSync } from 'node:fs';
/// ```
use std::fs;
/// Import the path piece and path types.
/// What:
///  `Component` names a path piece,
/// and `Path` and `PathBuf` borrow and own paths (their sibling `OsStr` is one text piece).
/// Why:
///  Resolving `..` lexically walks components and builds owned candidate paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// What:
///  `resolve_lexically` joins one path text onto a base folder and removes `.` and `..` pieces.
/// Why:
///  The paths a test spell are relative to the crate,
///  its source folder or the reading file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveLexically(base: string, relative: string): string {
///   return resolve(base, relative);
/// }
/// ```
fn resolve_lexically(
    base: &Path,
    relative: &str,
) -> PathBuf {
    // What: `combined` is the absolute relative path or the base joined with it.
    // Why:  Both cases go through the same component cleanup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const combined = isAbsolute(relative) ? relative : join(base, relative);
    // ```
    let combined: PathBuf = if Path::new(relative).is_absolute() {
        PathBuf::from(relative)
    } else {
        base.join(relative)
    };
    // What: `kept` holds the surviving path pieces.
    // Why:  `..` removes the last ordinary piece from this list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = [];
    // ```
    let mut kept: Vec<Component<'_>> = Vec::new();
    for component in combined.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                // What: Pop the last ordinary piece when there is one.
                // Why:  A root piece stays in place against `..`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (kept.at(-1)?.kind === 'normal') kept.pop();
                // ```
                if matches!(kept.last(), Some(Component::Normal(_))) {
                    kept.pop();
                }
            }
            other => kept.push(other),
        }
    }
    // What: `output` is the owned path rebuilt from the kept pieces.
    // Why:  The caller compares it with repository paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return kept.join('/');
    // ```
    let mut output: PathBuf = PathBuf::new();
    for component in kept {
        output.push(component.as_os_str());
    }
    return output;
}

/// What:
///  `path_literals` lists the double-quoted string literals of one source that hold `../`.
/// Why:
///  A path of another package is written as such a literal beside a join or a read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathLiterals(text: string): string[] {
///   return [...text.matchAll(/"((?:[^"\\]|\\.)*)"/g)].map((match) => match[1]).filter((value) => value.includes('../'));
/// }
/// ```
fn path_literals(text: &str) -> Vec<String> {
    // What: `characters` is the source text as one flat list of characters.
    // Why:  The scanner steps over comments and string literals in one linear pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const characters = [...text];
    // ```
    let characters: Vec<char> = text.chars().collect();
    // What: `found` holds each such literal in reading order.
    // Why:  The caller resolves each one against its possible bases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found: string[] = [];
    // ```
    let mut found: Vec<String> = Vec::new();
    // What: `at` is the index of the character being read.
    // Why:  The loop moves forward over comments, strings and ordinary code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let at = 0;
    // ```
    let mut at: usize = 0;
    while at < characters.len() {
        // What: `character` is the character at the cursor.
        // Why:  Each start of a comment or string has its own branch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const character = characters[at];
        // ```
        let character: char = characters[at];
        if character == '/' && characters.get(at + 1) == Some(&'/') {
            // What: Skip a line comment to the end of its line.
            // Why:  A path in a comment is not read by any test.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (at < characters.length && characters[at] !== '\n') at += 1;
            // ```
            at += 2;
            while at < characters.len() && characters[at] != '\n' {
                at += 1;
            }
            continue;
        }
        if character == '/' && characters.get(at + 1) == Some(&'*') {
            // What: Skip a block comment to its closing marker.
            // Why:  Documentation and comments are not test code.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (!(characters[at] === '*' && characters[at + 1] === '/')) at += 1;
            // ```
            at += 2;
            while at + 1 < characters.len() && !(characters[at] == '*' && characters[at + 1] == '/')
            {
                at += 1;
            }
            at = (at + 2).min(characters.len());
            continue;
        }
        if character == '"' {
            // What: Read one string literal between double quotes.
            // Why:  A path that leaves the crate is written in one of them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let literal = '';
            // at += 1;
            // while (characters[at] !== '"') { literal += characters[at]; at += 1; }
            // ```
            at += 1;
            // What: `literal` collects the string's characters.
            // Why:  The value is compared after the closing quote.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let literal = '';
            // ```
            let mut literal: String = String::new();
            while at < characters.len() {
                let inner: char = characters[at];
                if inner == '\\' {
                    // What: Keep the escaped character and skip the backslash.
                    // Why:  A quoting escape does not end the literal.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // at += 1;
                    // ```
                    if let Some(escaped) = characters.get(at + 1) {
                        literal.push(*escaped);
                    }
                    at += 2;
                    continue;
                }
                if inner == '"' {
                    at += 1;
                    break;
                }
                literal.push(inner);
                at += 1;
            }
            if literal.contains("../") {
                found.push(literal);
            }
            continue;
        }
        at += 1;
    }
    return found;
}

/// What:
///  `test_source_files` lists every test source file below one source folder.
/// Why:
///  The walk answers without recursion and follows no symbolic link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function testSourceFiles(root: string): string[] {
///   const files: string[] = [];
///   const folders = [root];
///   while (folders.length > 0) { ... }
///   return files;
/// }
/// ```
fn test_source_files(source_root: &Path) -> Vec<PathBuf> {
    // What: `files` collects the test files found.
    // Why:  The caller reads each one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files: string[] = [];
    // ```
    let mut files: Vec<PathBuf> = Vec::new();
    // What: `folders` is the work stack of folders left to list.
    // Why:  A stack keeps the walk iterative on a deep tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folders = [root];
    // ```
    let mut folders: Vec<PathBuf> = vec![source_root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry_result in fs::read_dir(folder.as_path()).expect("a wrapper source folder lists") {
            // What: `entry` is one folder entry.
            // Why:  Its type and name decide whether it is visited.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const entry = entries[i];
            // ```
            let entry = entry_result.expect("a wrapper source entry reads");
            // What: `file_type` is the entry's kind without following a link.
            // Why:  A folder is pushed and a test file is collected.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const fileType = entry.fileType;
            // ```
            let file_type = entry
                .file_type()
                .expect("a wrapper source entry has a type");
            // What: `path` is the entry's full path.
            // Why:  Both branches keep or visit it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const path = join(folder, entry.name);
            // ```
            let path: PathBuf = entry.path();
            if file_type.is_dir() {
                folders.push(path);
                continue;
            }
            if !file_type.is_file() {
                continue;
            }
            // What: `name` is the file's own name.
            // Why:  The crate names every test source with a `_tests.rs` or `_test.rs` ending.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const name = entry.name;
            // ```
            let name: String = entry.file_name().to_string_lossy().into_owned();
            if name.ends_with("_tests.rs") || name.ends_with("_test.rs") {
                files.push(path);
            }
        }
    }
    return files;
}

/// What:
///  The check that every existing file of another package a wrapper test spells as a path is in the gate snapshot.
/// Why:
///  A missing sample exchange file reached `main` and failed 24 tests in the night.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const read of foreignReads) assert(snapshotHas(read), read);
/// ```
#[test]
fn every_other_package_file_a_wrapper_test_reads_is_in_the_gate_snapshot() {
    // What: `root` is the repository root.
    // Why:  The wrapper, its package root and the snapshot all resolve below it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = repositoryRoot();
    // ```
    let root: PathBuf = repository_root();
    // What: `package_root` is the folder holding every package.
    // Why:  A read of another package resolves below it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageRoot = join(root, 'package');
    // ```
    let package_root: PathBuf = root.join("package");
    // What: `crate_root` is the wrapper's own folder.
    // Why:  Reads inside it are already copied and are left out of the check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const crateRoot = join(packageRoot, 'git-policy/cli');
    // ```
    let crate_root: PathBuf = package_root.join("git-policy/cli");
    // What: `source_root` is the wrapper's source folder.
    // Why:  The test files live below it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sourceRoot = join(crateRoot, 'src');
    // ```
    let source_root: PathBuf = crate_root.join("src");
    // What: `context` is a disposable folder for the copied gate snapshot.
    // Why:  The snapshot is the files a container receives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const context = mkdtempSync(join(targetTmp, 'snapshot-foreign-reads-'));
    // ```
    let context = tempfile::Builder::new()
        .prefix("snapshot-foreign-reads-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("a snapshot scratch folder is made");
    copy_source_snapshot(
        package_root.as_path(),
        root.as_path(),
        crate_root.as_path(),
        context.path(),
    )
    .expect("the gate snapshot copies");
    // What: `reads` maps every existing foreign file to the test files that spell it.
    // Why:  The failure names both the missing file and a reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reads = new Map<string, Set<string>>();
    // ```
    let mut reads: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for file in test_source_files(source_root.as_path()) {
        // What: `text` is one test source's whole text.
        // Why:  Its path literals are read from it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = readFileSync(file, 'utf8');
        // ```
        let text: String = fs::read_to_string(file.as_path()).expect("a wrapper test source reads");
        // What: `parent` is the reading file's folder.
        // Why:  A path beside a source file resolves against it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parent = dirname(file);
        // ```
        let parent: &Path = file.parent().expect("a source file has a folder");
        // What: `relative_file` is the source's path below the wrapper crate.
        // Why:  The failure names the reading test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const relativeFile = relative(crateRoot, file);
        // ```
        let relative_file: String = file
            .strip_prefix(crate_root.as_path())
            .expect("a test source lies in the wrapper crate")
            .to_string_lossy()
            .replace('\\', "/");
        for literal in path_literals(text.as_str()) {
            for base in [
                root.as_path(),
                crate_root.as_path(),
                source_root.as_path(),
                parent,
            ] {
                // What: `resolved` is the literal joined onto one of its possible bases.
                // Why:  The same spelling means different files against crate, source and file folders.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const resolved = resolveLexically(base, literal);
                // ```
                let resolved: PathBuf = resolve_lexically(base, literal.as_str());
                if !resolved.starts_with(package_root.as_path())
                    || resolved.starts_with(crate_root.as_path())
                    || crate_root.starts_with(resolved.as_path())
                    || !resolved.exists()
                {
                    continue;
                }
                // What: `relative` is the file's path from the repository root.
                // Why:  Snapshot entries and the container keep repository paths.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const relative = relative(root, resolved);
                // ```
                let relative: String = resolved
                    .strip_prefix(root.as_path())
                    .expect("a package path lies below the repository root")
                    .to_string_lossy()
                    .replace('\\', "/");
                reads
                    .entry(relative)
                    .or_default()
                    .insert(relative_file.clone());
            }
        }
    }
    assert!(
        reads.contains_key("package/chromapm/cli/tests/what_other_programs_read"),
        "the walk finds chromapm's sample exchange folder the wrapper tests read: {:?}",
        reads.keys().collect::<Vec<&String>>()
    );
    // What: `missing` names every read file the snapshot did not copy.
    // Why:  The failure sends the reader to the snapshot entry to add.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const missing = [];
    // ```
    let mut missing: Vec<String> = Vec::new();
    for (relative, sources) in &reads {
        // What: `in_image_root` is whether the file lands below the copied image root.
        // Why:  The Containerfile copies that folder to `/work`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const inImageRoot = existsSync(join(context, imageRootDirectory, relative));
        // ```
        let in_image_root: bool = context
            .path()
            .join(IMAGE_ROOT_DIRECTORY)
            .join(relative)
            .exists();
        // What: `in_package` is whether the file lands in the path crate tree.
        // Why:  The Containerfile copies each crate from the context package folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const inPackage = existsSync(join(context, relative));
        // ```
        let in_package: bool = context.path().join(relative).exists();
        if !in_image_root && !in_package {
            missing.push(format!(
                "{relative} read by {}",
                sources.iter().cloned().collect::<Vec<String>>().join(", ")
            ));
        }
    }
    assert!(
        missing.is_empty(),
        "the gate snapshot misses files a wrapper test reads: {missing:?}"
    );
}

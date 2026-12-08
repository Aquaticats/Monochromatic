//! What:
//!  The guard on the source folder the layout plan's step 7 replaces:
//!  a folder named `policy` directly under `src/native`,
//!  and a line of `layout-allow-list/folder-rule.txt` that names `src/native/policy`.
//!  The third relation a move leaves behind is a registry of shipped checks that shares a folder with the
//!  check it names,
//!  is the registry's own control in `policy/policy_checks_tests.rs`,
//!  which reads this file's ledger for the line that tolerates it.
//!  Each finding is held by one line of the ledger beside this file,
//!  and the ledger may only shrink.
//! Why:
//!  `package/git-policy/cli/src/native/policy/` holds the engine,
//!  the checks and the fixes today,
//!  and step 7 places its files in the folders the placement data names
//!  (`doc/planning/cli-git-source-layout-target-tree-files.md`,
//!  the 31 rows beginning `<- src/native/policy/`,
//!  and the 14 modules the plan's prefix rule places).
//!  The split measured on 2026-12-07 needs 30 more allow-list lines than it empties,
//!  so it waits for the owner
//!  (`doc/planning/cli-git-source-layout-step-7-the-policy-folder-split-grows-the-allow-list.md`),
//!  and the tree keeps the folder and its 70 list lines until then.
//!  A round that lands the move deletes the ledger's lines as it goes,
//!  so the two states are told apart by this file alone:
//!  while a line stands,
//!  the state it names may stand;
//!  the day the state goes,
//!  a line left behind fails here.
//! Scope:
//!  the entries directly under `src/native`,
//!  read as folders by their own type
//!  (`entry.file_type()`,
//!  never `path.is_dir()`,
//!  which follows a link);
//!  every line of the allow list,
//!  comments included;
//!  A folder named `policy` deeper in the tree,
//!  as `the_built_in_policies/policy` of a later split,
//!  is no subject of this guard:
//!  no target folder holds a folder of that name,
//!  and a child of a folder is named by its own folder's rule.
//!  A `uses/` link is not a source folder,
//!  so a link whose name is `policy` is no finding here.
//! Excuses:
//!  `the_policy_folder_stands_no_more.txt` beside this file,
//!  one line per finding the tree still holds:
//!  `folder <path>` for a source folder that may stand,
//!  `allow-list <path>` for a path some line of the allow list may name,
//!  and `registry-loop <folder> <folder>` for two folders that may use each other.
//!  A line whose state has gone is a finding of its own,
//!  so the ledger can only shrink,
//!  and the control fails until a round deletes it.
//! Anchor:
//!  `src/native/lib.rs` declares `pub mod policy;` or,
//!  once the split lands,
//!  `pub mod running_every_check_in_order;`,
//!  so a reading that reached another tree cannot pass.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const folders = readdirSync(join(manifest, 'src', 'native'), { withFileTypes: true })
//!   .filter((entry) => entry.isDirectory()).map((entry) => entry.name);
//! for (const name of folders.filter((name) => name === 'policy')) require(ledger, `folder src/native/${name}`);
//! for (const line of readFileSync(allowList, 'utf8').split('\n').filter((l) => l.includes('src/native/policy'))) require(ledger, 'allow-list src/native/policy');
//! for (const excuse of ledger.filter((e) => e.startsWith('folder '))) require(folders, excuse);
//! ```

use std::{
    fs::{
        self,
        DirEntry,
    },
    path::{
        Path,
        PathBuf,
    },
};

/// The ledger of the states this guard tolerates today,
/// one line per finding it would otherwise report.
const THE_LEDGER: &str = include_str!("the_policy_folder_stands_no_more.txt");

/// The folder the layout plan's step 7 replaces,
/// named once so the three readings below agree on it.
const THE_POLICY_FOLDER: &str = "src/native/policy";

/// What:
///  `pub(crate) fn ledger_entries() -> Vec<String>` is the ledger's entries as they stand in the crate's own build.
/// Why:
///  The registry's own control reads the same ledger,
///  and one reading keeps the two from parting the day the file moves or a line is added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const ledgerEntries = (): string[] => entriesOf(THE_LEDGER);
/// ```
pub(crate) fn ledger_entries() -> Vec<String> {
    return entries_of(THE_LEDGER);
}

/// What:
///  `fn entries_of(text: &str) -> Vec<String>` is the ledger's lines with its comments and blank lines dropped.
///  The siblings a reader might expect are `&str` and `String`:
///  the borrowed slice is a line as the ledger holds it,
///  and the owned `String` outlives the text.
/// Why:
///  A reason is written above the lines it covers,
///  so only the entries are compared with the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entriesOf = (text: string): string[] => text.split('\n').map((l) => l.trim())
///   .filter((l) => l && !l.startsWith('#'));
/// ```
fn entries_of(text: &str) -> Vec<String> {
    return text
        .lines()
        .map(str::trim)
        .filter(|line| return !line.is_empty() && !line.starts_with('#'))
        .map(String::from)
        .collect();
}

/// What:
///  `fn source_folders_below(root: &Path) -> Vec<String>` is the name of every folder that stands directly in `root`.
///  Its siblings `usize`,
///  `u32` and `i64` answer a count or a number,
///  where `String` answers the name a folder has,
///  which is what this guard is written about.
/// Why:
///  The finding is about a name and not about how many folders stand there,
///  and a reader of a failed run needs the name it found.
///  Each entry is asked its own type rather than `Path::is_dir`,
///  so a `uses/` link is read as a link and never as the folder it points at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sourceFoldersBelow(root: string): string[] {
///   return readdirSync(root, { withFileTypes: true })
///     .filter((entry) => entry.isDirectory())
///     .map((entry) => entry.name)
///     .sort();
/// }
/// ```
fn source_folders_below(root: &Path) -> Vec<String> {
    // What: every entry `read_dir` hands back, or the reason the folder could not be read.
    // Why:  An unreadable folder must fail the guard rather than pass it with an empty list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listing = readdirSync(root, { withFileTypes: true });
    // ```
    let listing = fs::read_dir(root).expect("the source folder holds the folders this guard reads");
    let mut names: Vec<String> = Vec::<String>::new();
    for entry in listing {
        // What: one entry of the folder, or the error the file system answered with.
        // Why:  One unreadable entry is a finding of this guard and never a case to skip.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry: Dirent = listing[i];
        // ```
        let readable: DirEntry = entry.expect("an entry of the source folder is readable");
        // What: the entry's own type, which for a link says "link" rather than what it points at.
        // Why:  `file_type()` never follows a link, and `is_dir` would report a `uses/` link's target.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isFolder = entry.isDirectory();
        // ```
        let kind = readable.file_type().expect("an entry's type is readable");
        if !kind.is_dir() {
            continue;
        }
        names.push(readable.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    return names;
}

/// What:
///  `fn lines_naming(text: &str, path: &str) -> Vec<String>` is every line of an allow list that names `path`.
/// Why:
///  A finding names the line it is about,
///  and the ledger records that some line names the path,
///  so the reader answers both halves of that question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linesNaming = (text: string, path: string): string[] => text.split('\n').filter((l) => l.includes(path));
/// ```
fn lines_naming(
    text: &str,
    path: &str,
) -> Vec<String> {
    return text
        .lines()
        .filter(|line| return line.contains(path))
        .map(String::from)
        .collect();
}

/// What:
///  `fn crate_root() -> PathBuf` is this crate's own folder,
///  the one its `Cargo.toml` stands in.
/// Why:
///  The allow list is not a source file,
///  so it is read from the manifest folder rather than from `src/native`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateRoot = (): string => process.env.CARGO_MANIFEST_DIR!;
/// ```
fn crate_root() -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"));
}

/// What:
///  `fn anchor_is_read(root: &Path) -> bool` answers whether the library root declares the policy engine or its
///  replacement.
/// Why:
///  A scope that reached nothing passes every tree,
///  so one line the crate root cannot lose holds the reading to this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anchorIsRead = (root: string): boolean => {
///   const text = readFileSync(join(root, 'lib.rs'), 'utf8');
///   return text.includes('pub mod policy;') || text.includes('pub mod running_every_check_in_order;');
/// };
/// ```
fn anchor_is_read(root: &Path) -> bool {
    let text: String =
        fs::read_to_string(root.join("lib.rs")).expect("the library root is readable");
    return text.contains("pub mod policy;")
        || text.contains("pub mod running_every_check_in_order;");
}

/// What:
///  `fn excuse_of(entries: &[String], shape: &str, first: &str) -> bool` answers whether the ledger holds the line
///  that tolerates one finding of the two shapes this guard reports.
/// Why:
///  One line covers one finding,
///  and the two shapes are read by one question so a line of a shape nobody reads is a finding of its own.
///  The third shape,
///  `registry-loop`,
///  is read by the registry's own control beside the folder itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const excused = (entries: string[], shape: string, first: string): boolean =>
///   entries.includes(`${shape} ${first}`);
/// ```
fn excuse_of(
    entries: &[String],
    shape: &str,
    first: &str,
) -> bool {
    let wanted: String = format!("{shape} {first}");
    return entries.iter().any(|entry| return *entry == wanted);
}

/// The folder the plan replaces does not stand,
/// and the allow list does not name it;
/// and the ledger excuses each of them while the tree still holds it.
#[test]
fn the_policy_folder_stands_no_more_and_no_allow_list_line_names_it() {
    let root: PathBuf = crate::source_guard::source_scan_tests::source_root();
    assert!(
        anchor_is_read(root.as_path()),
        "the reading reached {} and found neither `pub mod policy;` nor `pub mod running_every_check_in_order;` in its lib.rs, so it is not about the crate it means",
        root.display()
    );
    let entries: Vec<String> = entries_of(THE_LEDGER);
    let mut findings: Vec<String> = Vec::<String>::new();
    for name in source_folders_below(root.as_path()) {
        if name != "policy" {
            continue;
        }
        // What: the path the ledger writes for this folder, which is its place in the tree.
        // Why:  one line excuses one folder, and the same line must die with it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = `src/native/${name}`;
        // ```
        let path: String = format!("src/native/{name}");
        if !excuse_of(entries.as_slice(), "folder", path.as_str()) {
            findings.push(format!(
                "{name} stands under {} and no line of the ledger excuses it; step 7 of the layout plan places its files in the folders the placement data names",
                root.display()
            ));
        }
    }
    let allow_list: String = fs::read_to_string(
        crate_root()
            .join("layout-allow-list")
            .join("folder-rule.txt"),
    )
    .expect("the folder rule's allow list stands beside the manifest");
    let naming: Vec<String> = lines_naming(allow_list.as_str(), THE_POLICY_FOLDER);
    if !naming.is_empty() && !excuse_of(entries.as_slice(), "allow-list", THE_POLICY_FOLDER) {
        findings.push(format!(
            "{} lines of the folder rule's allow list name `{THE_POLICY_FOLDER}` and no line of the ledger excuses them, first {:?}",
            naming.len(),
            naming.first()
        ));
    }
    assert!(findings.is_empty(), "{}", findings.join("; "));
}

/// Every line of the ledger still names a state the tree holds,
/// so a round that lands the move deletes the line it empties.
#[test]
fn every_ledger_line_still_names_a_state_the_tree_holds() {
    let root: PathBuf = crate::source_guard::source_scan_tests::source_root();
    let folders: Vec<String> = source_folders_below(root.as_path());
    let allow_list: String = fs::read_to_string(
        crate_root()
            .join("layout-allow-list")
            .join("folder-rule.txt"),
    )
    .expect("the folder rule's allow list stands beside the manifest");
    let mut dead: Vec<String> = Vec::<String>::new();
    for entry in entries_of(THE_LEDGER) {
        let mut words = entry.split_whitespace();
        let shape: &str = words.next().unwrap_or("");
        let first: &str = words.next().unwrap_or("");
        let held: bool = match shape {
            "folder" => folders
                .iter()
                .any(|name| return *name == first.rsplit('/').next().unwrap_or("")),
            "allow-list" => !lines_naming(allow_list.as_str(), first).is_empty(),
            // What: the registry loop is one folder's own control, which reads both ends and its ledger line.
            // Why:  this guard reads the ledger for the two shapes it reports, and a shape another control owns
            //       is excused here and checked there.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'registry-loop': return true; // owned by policy_checks_tests.rs
            // ```
            "registry-loop" => true,
            _ => false,
        };
        if !held {
            dead.push(entry);
        }
    }
    assert!(
        dead.is_empty(),
        "{} lines of the ledger name a state the tree no longer holds, so they must be deleted: {:?}",
        dead.len(),
        dead
    );
}

/// A planted folder list holding `policy` is read as one,
/// so the guard above is able to fail.
#[test]
fn a_planted_folder_and_ledger_are_read_for_the_line_they_share() {
    let planted: Vec<String> =
        entries_of("# a reason\nfolder src/native/policy\n\nallow-list src/native/policy\n");
    assert_eq!(
        planted,
        vec![
            String::from("folder src/native/policy"),
            String::from("allow-list src/native/policy"),
        ]
    );
    assert!(excuse_of(planted.as_slice(), "folder", "src/native/policy"));
    assert!(!excuse_of(planted.as_slice(), "folder", "src/native/other"));
}

//! What:
//!  The Git work a removal would leave named by nothing:
//!  an object only the worktree's own state names,
//!  and the worktrees whose own state that removal takes with the worktree it names.
//! Why:
//!  A removal deletes the worktree's own Git directory,
//!  and with it every name that can reach an object there:
//!  a detached `HEAD`,
//!  the references Git keeps per worktree
//!  (`refs/worktree/`,
//!  `refs/bisect/`,
//!  `refs/rewritten/`),
//!  the logs under `logs` (the `HEAD` reflog,
//!  which names the commit after every amend,
//!  reset and rebase made in
//!  the worktree),
//!  and the records of an operation that stopped
//!  (`ORIG_HEAD`,
//!  `MERGE_HEAD`,
//!  `CHERRY_PICK_HEAD`,
//!  `REVERT_HEAD`,
//!  `REBASE_HEAD`,
//!  `MERGE_AUTOSTASH`,
//!  `BISECT_LOG`,
//!  `BISECT_EXPECTED_REV`,
//!  `FETCH_HEAD`,
//!  and the files inside `rebase-merge/`,
//!  `rebase-apply/` and `sequencer/`).
//!  The owner's rule is that a removal never destroys Git work:
//!  "a commit that no reference holds" is never destroyed by a removal
//!  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
//!  "How far the protection of a worktree being removed reaches",
//!  2026-11-12T13:04:14-05:00).
//!  A commit no name that survives the removal reaches is one `git gc --prune=now` takes,
//!  so this question answers the reason the caller keeps the worktree,
//!  and nothing here keeps an object or deletes one:
//!  the person gives the commit a name of their own and runs the removal again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const taken = theWorktreesItTakes(target, admin); // [{ root, admin }]
//! const reasons = gitWorkARemovalWouldStrand(context, commonDir, taken); // string[], or the reason nothing was proven
//! ```

// What:     `use crate::transaction_git::{GitContext, GitOutput, GitRequest, run_git};`
//           imports how a Git is started and what it answers.
// Why:      The question is Git's own reachability reading, so it asks Git rather than walking objects itself.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runGit, type GitContext, type GitRequest } from '../transaction/transaction_git';
// ```
use crate::transaction_git::{
    GitContext,
    GitOutput,
    GitRequest,
    run_git,
};
// What:     `use crate::worktree_ladder_target::checkout_environment;` imports the two variables that
//           make a Git read one named worktree rather than the one its working directory is in.
// Why:      The references Git keeps per worktree are read from that worktree's own Git directory.
//
// In TS you'd write (pseudocode):
// ```ts
// import { checkoutEnvironment } from './worktree_ladder_target';
// ```
use crate::worktree_ladder_target::checkout_environment;
// What:     `use std::ffi::OsString;` imports owned operating-system text.
// Why:      A Git argument is an `OsString`, because a path may hold bytes no `String` can.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — a string is text; a path is bytes that need not be text.
// ```
use std::ffi::OsString;
// What:     `use std::path::{Path, PathBuf};` imports the borrowed path type and its owned sibling.
// Why:      A worktree is lent to the question and each taken worktree's two paths are kept in a list.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path, PathBuf } from '../paths';
// ```
use std::path::{
    Path,
    PathBuf,
};

/// The start of every reference namespace Git keeps in one worktree rather than in the repository.
/// Why:
///  Git's own list (`REFS_PER_WORKTREE` in Git's `refs.c`) is these three namespaces,
///  and a removal deletes all of them with the worktree's own Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PER_WORKTREE_PREFIXES = ['refs/worktree/', 'refs/bisect/', 'refs/rewritten/'];
/// ```
const PER_WORKTREE_PREFIXES: &[&str] = &["refs/worktree/", "refs/bisect/", "refs/rewritten/"];

/// How many digits of an object a sentence shows.
/// Why:
///  A person matches an object by the prefix Git prints beside it,
///  and twelve digits are that prefix with room to be unambiguous.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHOWN_DIGITS = 12;
/// ```
const SHOWN_DIGITS: usize = 12;

/// How many objects one answer names before it counts the rest.
/// Why:
///  A person decides about their own commits,
///  and a list longer than a few would bury the sentence the first ones sit in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHOWN_OBJECTS = 3;
/// ```
const SHOWN_OBJECTS: usize = 3;

/// How many digits a SHA-1 object name has,
/// which is one length a name in a record can hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHA1_DIGITS = 40;
/// ```
const SHA1_DIGITS: usize = 40;

/// How many digits a SHA-256 object name has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHA256_DIGITS = 64;
/// ```
const SHA256_DIGITS: usize = 64;

/// How many bytes of one log or record this program reads before it treats the file as one it cannot read.
/// Why:
///  A reflog of a busy worktree is hundreds of kilobytes and a `git-rebase-todo` a few,
///  so this bound holds every record Git writes while keeping a runaway file out of memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_RECORD_LIMIT = 8 * 1024 * 1024;
/// ```
const NAME_RECORD_LIMIT: u64 = 8 << 20;

/// The records a worktree's own Git directory keeps directly that can name an object.
/// Why:
///  Each is Git's own record of an operation,
///  and a removal deletes it with the directory:
///  `ORIG_HEAD` after a reset or a rebase,
///  `MERGE_HEAD` of a merge that stopped,
///  `CHERRY_PICK_HEAD` and `REVERT_HEAD`,
///  `REBASE_HEAD` of a stopped rebase,
///  `MERGE_AUTOSTASH` of a merge whose autostash waits,
///  `BISECT_LOG`,
/// `BISECT_EXPECTED_REV` and `BISECT_START` of a bisect,
///  and `FETCH_HEAD`,
/// which `git-fetch(1)` writes for what it brought here.
///  A commit made here and fetched by its object name is named by nothing else,
///  so a question that left `FETCH_HEAD` out let a collection take it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMING_RECORDS = ['ORIG_HEAD', 'MERGE_HEAD', 'CHERRY_PICK_HEAD', 'REVERT_HEAD', 'REBASE_HEAD', 'MERGE_AUTOSTASH', 'BISECT_LOG', 'BISECT_EXPECTED_REV', 'BISECT_START', 'FETCH_HEAD'];
/// ```
const NAMING_RECORDS: &[&str] = &[
    "ORIG_HEAD",
    "MERGE_HEAD",
    "CHERRY_PICK_HEAD",
    "REVERT_HEAD",
    "REBASE_HEAD",
    "MERGE_AUTOSTASH",
    "BISECT_LOG",
    "BISECT_EXPECTED_REV",
    "BISECT_START",
    "FETCH_HEAD",
];

/// The records inside the directories an operation in progress keeps,
/// with the directory each stands in.
/// Why:
///  A rebase,
/// an `am`,
/// a cherry-pick of several commits and a bisect keep their place in a directory,
///  and these are the files there that name a commit;
///  the messages and patch bodies beside them are text a person wrote,
///  and a name read out of those would keep a worktree for a commit nothing names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMING_RECORD_FILES = [['rebase-merge', 'onto'], ['rebase-merge', 'orig-head'], ...];
/// ```
const NAMING_RECORD_FILES: &[(&str, &str)] = &[
    ("rebase-merge", "onto"),
    ("rebase-merge", "orig-head"),
    ("rebase-merge", "stopped-sha"),
    ("rebase-merge", "git-rebase-todo"),
    ("rebase-merge", "git-rebase-todo.backup"),
    ("rebase-merge", "done"),
    ("rebase-merge", "dropped"),
    ("rebase-merge", "rewritten-list"),
    ("rebase-merge", "autostash"),
    ("rebase-apply", "onto"),
    ("rebase-apply", "orig-head"),
    ("rebase-apply", "rewritten"),
    ("rebase-apply", "autostash"),
    ("sequencer", "head"),
    ("sequencer", "todo"),
    ("sequencer", "abort-safety"),
];

/// What:
///  One worktree a removal takes:
///  the directory the removal deletes,
///  and the Git directory that holds its own state.
/// Why:
///  Every question a removal's guard asks is a question about what that removal takes,
///  and the answer names the worktree the object or the edit is in,
///  so a person looks for it where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Taken = { root: string; admin: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Taken {
    /// The worktree's own directory,
    /// which the removal deletes.
    pub(crate) root: PathBuf,
    /// Its own Git directory,
    /// which the removal deletes with it.
    pub(crate) admin: PathBuf,
}

/// What:
///  The worktrees a removal of `target` takes,
///  `target` first.
/// Why:
///  One list,
///  made once,
///  keeps every question of a removal about the same set:
///  a question that walked its own list would keep or miss a worktree the others do not know about.
///  The outer worktree comes first,
///  so a report about it reads first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWorktreesItTakes(target, admin): Taken[] { return [{ root: target, admin }]; }
/// ```
///
/// # Errors
///
/// The words for a registration this cannot read,
/// which keeps the outer worktree rather than reading as "nothing inside".
pub(crate) fn the_worktrees_it_takes(
    common_dir: &Path,
    target: &Path,
    admin: &Path,
) -> Result<Vec<Taken>, String> {
    let mut taken: Vec<Taken> = vec![Taken {
        root: target.to_path_buf(),
        admin: admin.to_path_buf(),
    }];
    for one in
        crate::worktree_landed_registrations::registrations_a_removal_takes(common_dir, target)?
    {
        taken.push(Taken {
            root: one.worktree,
            admin: one.admin,
        });
    }
    // What:     the worktree the person named first, then every worktree this repository registers inside it.
    // Why:      a removal deletes the nested checkouts and their own Git directories too, so their Git work is asked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return taken;
    // ```
    return Ok(taken);
}

/// What:
///  One object the worktree's own state names,
///  what it is,
///  and what names it there.
/// Why:
///  A sentence about a commit and a sentence about a tag are different sentences,
///  and the holder is what tells a person where the name came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Held = { object: string; kind: string; holder: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
struct Held {
    /// The object,
    /// as Git prints its full name.
    object: String,
    /// What Git says it is:
    /// `commit`,
    /// `tag`,
    /// `tree` or `blob`.
    kind: String,
    /// What names it here,
    /// as the person reads it.
    holder: String,
}

/// What:
///  Why a removal of these worktrees would leave Git work named by nothing,
///  as the sentences a person reads,
///  or the reason that could not be proven.
/// Why:
///  The one question a removal asks about the Git work its destroy would strand,
///  and the same answer serves the sweep,
///  the service's removal and the person's own command.
///  A reason that could not be proven keeps the worktree:
///  an unreadable log or a Git that answered nothing may name a commit this program cannot see,
///  and reading that as "nothing there" would delete the only thing that names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reasons = gitWorkARemovalWouldStrand(context, commonDir, places); // string[]; throws the reason
/// ```
///
/// # Errors
///
/// The words for a log,
/// a record or a Git answer this cannot read.
pub(crate) fn git_work_a_removal_would_strand(
    context: &GitContext,
    common_dir: &Path,
    places: &[Taken],
) -> Result<Vec<String>, String> {
    let mut said: Vec<String> = Vec::new();
    let mut counted: usize = 0;
    for one in places {
        let stranded: Vec<Held> =
            stranded_objects_in_one(context, common_dir, one.root.as_path(), one.admin.as_path())?;
        counted += stranded.len();
        for held in stranded {
            if said.len() < SHOWN_OBJECTS {
                said.push(sentence(one.root.as_path(), &held));
            }
        }
    }
    if counted > said.len() {
        said.push(format!(
            "and {} more objects that only a worktree being removed names",
            counted - said.len()
        ));
    }
    // What:     the sentences, one per stranded object, or nothing when none is stranded.
    // Why:      an empty answer is what lets the removal go on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return said;
    // ```
    return Ok(said);
}

/// What:
///  The objects of one worktree that only names dying with it reach.
/// Why:
///  A `HEAD` that names a branch survives the removal and one that names a commit does not;
///  a reference Git keeps in the worktree dies with it,
///  and so does every log and record under the worktree's own Git directory.
///  An object any name that survives the removal reaches is not stranded however many dying names hold it,
///  because Git's own collection keeps it.
///  The walk is bounded by the dying names,
///  and it starts with two file looks,
///  so a worktree that has neither a log nor a record costs no Git start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stranded = strandedObjectsInOne(context, common, root, admin); // Held[]; throws the reason
/// ```
fn stranded_objects_in_one(
    context: &GitContext,
    common_dir: &Path,
    root: &Path,
    admin: &Path,
) -> Result<Vec<Held>, String> {
    let mut held: Vec<Held> = Vec::new();
    let detached: Option<String> = detached_head(admin)?;
    if let Some(object) = detached {
        held.push(Held {
            object,
            kind: String::from("commit"),
            holder: String::from("its detached HEAD"),
        });
    }
    for (name, object) in per_worktree_references(context, root, admin)? {
        held.push(Held {
            object,
            kind: String::new(),
            holder: format!("the reference `{name}`"),
        });
    }
    for (object, holder) in names_that_die_with_the_worktree(admin)? {
        held.push(Held {
            object,
            kind: String::new(),
            holder,
        });
    }
    if held.is_empty() {
        return Ok(Vec::new());
    }
    let named: Vec<Held> = one_holder_per_object(held);
    let kinds: Vec<(String, String)> = kinds_of(
        context,
        common_dir,
        root,
        named
            .iter()
            .map(|one| return one.object.clone())
            .collect::<Vec<String>>()
            .as_slice(),
    )?;
    let mut candidates: Vec<Held> = Vec::new();
    for one in named {
        let Some((_, kind)) = kinds
            .iter()
            .find(|(object, _)| return the_same_object_name(object.as_str(), one.object.as_str()))
        else {
            // A name this repository no longer holds has nothing left to lose.
            continue;
        };
        candidates.push(Held {
            object: one.object,
            kind: kind.clone(),
            holder: one.holder,
        });
    }
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    let reachable: Vec<String> =
        objects_no_surviving_name_reaches(context, common_dir, root, candidates.as_slice())?;
    // What:     those candidates no name that survives the removal reaches.
    // Why:      a commit an amend took off a branch is still named by that branch's reflog,
    //           and one a reset left in a detached worktree is named by nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return candidates.filter((one) => reachable.includes(one.object));
    // ```
    return Ok(candidates
        .into_iter()
        .filter(|one| {
            return reachable
                .iter()
                .any(|object| return the_same_object_name(object.as_str(), one.object.as_str()));
        })
        .collect());
}

/// What:
///  One entry per object,
///  keeping the first name it has here.
/// Why:
///  Two records can name the same object,
///  and the sentence a person reads is written once for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unique = []; for (const one of held) if (!unique.some((u) => theSameObjectName(u.object, one.object))) unique.push(one);
/// ```
fn one_holder_per_object(held: Vec<Held>) -> Vec<Held> {
    let mut named: Vec<Held> = Vec::new();
    for one in held {
        let seen: bool = named
            .iter()
            .any(|other| return the_same_object_name(other.object.as_str(), one.object.as_str()));
        if !seen {
            named.push(one);
        }
    }
    return named;
}

/// What:
///  The commit a worktree's `HEAD` names when it names a commit,
///  nothing when it names a branch,
///  and the reason nothing may be removed when it names neither.
/// Why:
///  A detached `HEAD` is the one record that says which commit the worktree is on,
///  and Git's own removal deletes that record with the directory.
///  A `HEAD` that names neither a branch nor an object name is a record a killed writer can leave torn,
///  and it may name a commit this program cannot see,
///  so it is the reason the removal keeps the worktree rather than an answer of "not detached".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function detachedHead(admin): string | undefined; // throws the reason
/// ```
fn detached_head(admin: &Path) -> Result<Option<String>, String> {
    let bytes: Vec<u8> = crate::private_storage::read_regular_file(
        admin.join("HEAD").as_path(),
        NAME_RECORD_LIMIT,
    )
    .map_err(|refusal| {
        return format!(
            "the record that names the worktree's branch cannot be read ({}), so nothing proves which commit it holds",
            refusal_words(&refusal)
        );
    })?;
    let text: String = String::from_utf8(bytes).map_err(|_| {
        return String::from("a HEAD this program cannot read may name a commit of its own");
    })?;
    let line: &str = text.trim_end();
    if line.starts_with("ref: ") {
        // What:     a `HEAD` that names a branch, which outlives the worktree.
        // Why:      the commits of that branch are kept by the branch, whatever this worktree holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return Ok(None);
    }
    if is_an_object_name(line) {
        // What:     a `HEAD` that names an object directly, which is what "detached" means.
        // Why:      no branch holds that commit, so this record is the only name of it here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return line.toLowerCase();
        // ```
        return Ok(Some(as_git_prints_an_object_name(line)));
    }
    return Err(format!(
        "the record HEAD at {} names neither a branch nor a commit, so nothing proves which commit it holds and a removal could delete the only name of one",
        admin.display()
    ));
}

/// What:
///  The references Git keeps in one worktree,
///  with the object each names.
/// Why:
///  Those references live in the worktree's own Git directory and the removal deletes them,
///  so an object they alone name dies with it,
///  and a person's `refs/worktree/person-keep` is the ordinary way to be in that state.
///  A directory holding no reference has none,
///  and asking Git there would cost a process for nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function perWorktreeReferences(context, root, admin): [name, object][]; // throws the reason
/// ```
fn per_worktree_references(
    context: &GitContext,
    root: &Path,
    admin: &Path,
) -> Result<Vec<(String, String)>, String> {
    if !admin.join("refs").is_dir() && !admin.join("packed-refs").exists() {
        return Ok(Vec::new());
    }
    let arguments: Vec<OsString> = [
        OsString::from("for-each-ref"),
        OsString::from("--format=%(refname)%09%(objectname)"),
        OsString::from("refs/worktree"),
        OsString::from("refs/bisect"),
        OsString::from("refs/rewritten"),
    ]
    .to_vec();
    let request: GitRequest = GitRequest {
        cwd: root.to_path_buf(),
        arguments,
        without_prefix: true,
        environment: checkout_environment(admin, root),
        ..GitRequest::default()
    };
    let output: GitOutput = run_git(context, &request).map_err(|error| {
        return format!("the references this worktree keeps cannot be listed ({error})");
    })?;
    if output.code != Some(0) {
        return Err(format!(
            "the references this worktree keeps cannot be listed ({})",
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ));
    }
    let mut found: Vec<(String, String)> = Vec::new();
    for line in String::from_utf8_lossy(output.stdout.as_slice()).lines() {
        let Some((name, object)) = line.split_once('\t') else {
            continue;
        };
        if object.is_empty() {
            continue;
        }
        found.push((name.to_owned(), as_git_prints_an_object_name(object)));
    }
    return Ok(found);
}

/// What:
///  Every object a worktree's own Git directory names in a log or a record that a removal deletes with it,
///  with the record that names it.
/// Why:
///  These are the names a reflog is:
///  the `HEAD` reflog after an amend,
///  a reset or a rebase in the worktree,
///  a reference's own log,
///  and the records of an operation that stopped.
///  A log line Git would not read as a reflog entry names nothing,
///  so a file whose lines Git cannot read is no proof that nothing is lost there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesThatDieWithTheWorktree(admin): [object, holder][]; // throws the reason
/// ```
fn names_that_die_with_the_worktree(admin: &Path) -> Result<Vec<(String, String)>, String> {
    let mut held: Vec<(String, String)> = Vec::new();
    for path in files_beneath(admin.join("logs").as_path()).map_err(|error| {
        return format!("nothing proves which logs of the worktree would go with it ({error})");
    })? {
        let Some(name) = path.file_name() else {
            continue;
        };
        if !is_a_reflog_file_name(name.as_encoded_bytes()) {
            continue;
        }
        let holder: String = log_holder(admin, path.as_path());
        let text: Vec<u8> =
            crate::private_storage::read_regular_file(path.as_path(), NAME_RECORD_LIMIT).map_err(
                |refusal| {
                    return format!(
                        "{holder} cannot be read ({}), so nothing proves which commit it holds",
                        refusal_words(&refusal)
                    );
                },
            )?;
        for line in complete_lines(text.as_slice()) {
            let Some((old, new)) = reflog_line_names(line) else {
                continue;
            };
            for object in [old, new] {
                if object.bytes().all(|byte| return byte == b'0') {
                    continue;
                }
                held.push((object, holder.clone()));
            }
        }
    }
    for name in NAMING_RECORDS {
        let holder: String = format!("the record `{name}`");
        let text: Vec<u8> = read_a_record_or_nothing(admin.join(name).as_path(), holder.as_str())?;
        push_object_names(&mut held, text.as_slice(), holder);
    }
    for &(directory, name) in NAMING_RECORD_FILES {
        let holder: String = format!("the record `{directory}/{name}`");
        let text: Vec<u8> =
            read_a_record_or_nothing(admin.join(directory).join(name).as_path(), holder.as_str())?;
        push_object_names(&mut held, text.as_slice(), holder);
    }
    return Ok(held);
}

/// What:
///  The bytes of one record of an operation that may be in progress,
///  or nothing when the record is not there,
///  and the reason nothing may be removed when it is there and cannot be read.
/// Why:
///  A record that cannot be read may hold the only surviving name of a commit,
///  and answering "no record" for it would delete that name with the worktree.
///  Only a name that is not there is no name:
///  every other refusal,
///  from a permission to a named pipe,
///  is the reason the removal stops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readARecordOrNothing(path, holder): Uint8Array; // empty when missing; throws otherwise
/// ```
fn read_a_record_or_nothing(
    path: &Path,
    holder: &str,
) -> Result<Vec<u8>, String> {
    return match crate::private_storage::read_regular_file(path, NAME_RECORD_LIMIT) {
        Ok(text) => Ok(text),
        Err(crate::private_storage::ReadRefusal::Missing) => Ok(Vec::new()),
        Err(refusal) => Err(format!(
            "{holder} cannot be read ({}), so nothing proves which commit it holds",
            refusal_words(&refusal)
        )),
    };
}

/// What:
///  What a read that refused means to a person,
///  for a log or a record of a worktree being removed.
/// Why:
///  The sentences of this question say why nothing was proven,
///  and a refusal that names its cause is what lets the person fix it:
///  a name that is no plain file is a planted pipe or link,
///  while an input-output error is the file system's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalWords(refusal): string;
/// ```
fn refusal_words(refusal: &crate::private_storage::ReadRefusal) -> String {
    return match refusal {
        crate::private_storage::ReadRefusal::Missing => String::from("nothing exists at that name"),
        crate::private_storage::ReadRefusal::NotRegular => {
            String::from("it is not a plain file (a named pipe, a device or a directory)")
        }
        crate::private_storage::ReadRefusal::TooLarge => {
            format!("it holds more than {NAME_RECORD_LIMIT} bytes")
        }
        crate::private_storage::ReadRefusal::Io(error) => {
            format!("the file system refused the read ({error})")
        }
    };
}

/// What:
///  The words for the log at `path`,
///  as the person reads them in a sentence.
/// Why:
///  The `HEAD` reflog is the one whose loss a person understands at once,
///  and every other log is named by the reference it belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function logHolder(admin, path): string;
/// ```
fn log_holder(
    admin: &Path,
    path: &Path,
) -> String {
    let shown: &Path = path.strip_prefix(admin).unwrap_or(path);
    let text: String = shown.display().to_string();
    return match text.as_str() {
        "logs/HEAD" => String::from("its HEAD reflog"),
        _ => format!("the log `{text}`"),
    };
}

/// What:
///  Every object name in `text`,
///  with `holder` as what names it.
/// Why:
///  A record's text is a word beside a commit at most,
///  so the names in it are read by shape alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushObjectNames(held, text, holder): void;
/// ```
fn push_object_names(
    held: &mut Vec<(String, String)>,
    text: &[u8],
    holder: String,
) {
    for word in String::from_utf8_lossy(text).split_ascii_whitespace() {
        if is_an_object_name(word) && word.bytes().any(|byte| return byte != b'0') {
            held.push((as_git_prints_an_object_name(word), holder.clone()));
        }
    }
}

/// What:
///  What Git says each of these objects is,
///  for those this repository still holds.
/// Why:
///  A record can name an object a collection already took,
///  and asking a commit question about a missing object proves nothing;
///  a tree or a blob is no commit,
///  and reachability answers for a commit alone,
///  so the kind decides which question is asked.
///  One `cat-file --batch-check` answers every candidate at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kindsOf(context, commonDir, root, candidates): [object, kind][]; // throws the reason
/// ```
fn kinds_of(
    context: &GitContext,
    common_dir: &Path,
    root: &Path,
    candidates: &[String],
) -> Result<Vec<(String, String)>, String> {
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    let mut input: String = String::new();
    for object in candidates {
        input.push_str(object);
        input.push('\n');
    }
    let arguments: Vec<OsString> =
        [OsString::from("cat-file"), OsString::from("--batch-check")].to_vec();
    let request: GitRequest = GitRequest {
        cwd: root.to_path_buf(),
        arguments,
        without_prefix: true,
        input: Some(input.into_bytes()),
        ..GitRequest::default()
    };
    let owned: GitContext = with_the_repository(context, common_dir);
    let output: GitOutput = run_git(&owned, &request).map_err(|error| {
        return format!(
            "nothing proves which of the objects a record names this repository still holds ({error})"
        );
    })?;
    if output.code != Some(0) {
        return Err(format!(
            "nothing proves which of the objects a record names this repository still holds ({})",
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ));
    }
    let mut kinds: Vec<(String, String)> = Vec::new();
    for line in String::from_utf8_lossy(output.stdout.as_slice()).lines() {
        // `<name> <type> <size>`, and `<name> missing` for one that is gone.
        let fields: Vec<&str> = line.split_ascii_whitespace().collect();
        let [name, kind, ..] = fields.as_slice() else {
            continue;
        };
        if *kind == "missing" {
            continue;
        }
        kinds.push((as_git_prints_an_object_name(name), (*kind).to_owned()));
    }
    return Ok(kinds);
}

/// What:
///  The context a question that carries its input in a file needs:
///  the repository's own common Git directory.
/// Why:
///  A request with input is fed from a private file under the repository's scratch directory,
///  and a context without a common directory ends in a defect rather than an answer,
///  which a guard would read as a refusal of every worktree it was asked about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withTheRepository(context, commonDir): GitContext { return { ...context, commonDir }; }
/// ```
fn with_the_repository(
    context: &GitContext,
    common_dir: &Path,
) -> GitContext {
    let mut owned: GitContext = context.clone();
    owned.common_dir = Some(common_dir.to_path_buf());
    return owned;
}

/// What:
///  Those of the candidates that no name surviving the removal reaches,
///  and so no ancestor of one either.
/// Why:
///  Git's own collection keeps what any reference or log it reads reaches,
///  and every ancestor of what those name,
///  so the question is reachability and not the bytes of a record.
///  One `rev-list --objects` with the dying names as tips and the surviving names as exclusions answers it for
///  all of them at once,
///  and its walk is bounded by the dying names rather than by the repository's history.
///  A commit is asked with `--objects`,
///  because a tag tip is peeled by Git and the objects below a tip are what dies with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function objectsNoSurvivingNameReaches(context, commonDir, root, candidates): string[]; // throws the reason
/// ```
fn objects_no_surviving_name_reaches(
    context: &GitContext,
    common_dir: &Path,
    root: &Path,
    candidates: &[Held],
) -> Result<Vec<String>, String> {
    let mut input: String = String::new();
    let mut tips: usize = 0;
    for one in candidates {
        if one.kind != "commit" && one.kind != "tag" {
            // A tree or a blob is no revision Git's walk can start from, and no walk answers for it.
            continue;
        }
        input.push_str(one.object.as_str());
        input.push('\n');
        tips += 1;
    }
    let surviving: Vec<String> = surviving_names(context, common_dir, root)?;
    for name in surviving {
        input.push('^');
        input.push_str(name.as_str());
        input.push('\n');
    }
    let mut reached: Vec<String> = Vec::new();
    if tips > 0 {
        let arguments: Vec<OsString> = [
            OsString::from("rev-list"),
            OsString::from("--objects"),
            OsString::from("--no-object-names"),
            OsString::from("--stdin"),
        ]
        .to_vec();
        let request: GitRequest = GitRequest {
            cwd: root.to_path_buf(),
            arguments,
            without_prefix: true,
            input: Some(input.into_bytes()),
            ..GitRequest::default()
        };
        let owned: GitContext = with_the_repository(context, common_dir);
        let output: GitOutput = run_git(&owned, &request).map_err(|error| {
            return format!("nothing proves which objects no surviving name reaches ({error})");
        })?;
        if output.code != Some(0) {
            return Err(format!(
                "nothing proves which objects no surviving name reaches ({})",
                String::from_utf8_lossy(output.stderr.as_slice()).trim()
            ));
        }
        for line in String::from_utf8_lossy(output.stdout.as_slice()).lines() {
            let object: String = as_git_prints_an_object_name(line.trim());
            if !object.is_empty() {
                reached.push(object);
            }
        }
    }
    // What:     the objects the walk left, plus every candidate that is no commit and no tag.
    // Why:      no walk answers for a tree or a blob, and keeping it names it rather than deleting the only thing
    //           that holds it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const one of candidates) if (one.kind !== 'commit' && one.kind !== 'tag') reached.push(one.object);
    // ```
    for one in candidates {
        if one.kind != "commit" && one.kind != "tag" {
            reached.push(one.object.clone());
        }
    }
    return Ok(reached);
}

/// What:
///  The names that outlive a removal of the worktree:
///  every reference outside the namespaces Git keeps per worktree,
///  and every object a reflog under the common Git directory names in an entry Git's own expiry keeps.
/// Why:
///  Git's collection reads the references and the logs of the repository,
///  and a commit any of those reaches is kept however many dying names also hold it.
///  A reference is given by its name,
///  so Git peels a tag itself,
///  and an entry below `logs` counts only while Git's own expiry keeps it,
///  because the collection expires entries before it works out what to keep,
///  so an entry its expiry takes keeps nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function survivingNames(context, commonDir, root): string[]; // throws the reason
/// ```
fn surviving_names(
    context: &GitContext,
    common_dir: &Path,
    root: &Path,
) -> Result<Vec<String>, String> {
    let references: Vec<String> = reference_names(context, root)?;
    let mut names: Vec<String> = Vec::new();
    for one in &references {
        // What:     the references Git keeps per worktree, which die with it.
        // Why:      they live in the worktree's own Git directory, so they name nothing that outlives the removal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (PER_WORKTREE_PREFIXES.some((prefix) => one.startsWith(prefix))) continue;
        // ```
        if PER_WORKTREE_PREFIXES
            .iter()
            .any(|prefix| return one.starts_with(prefix))
        {
            continue;
        }
        names.push(one.clone());
    }
    names.append(&mut surviving_log_names(
        context,
        common_dir,
        references.as_slice(),
    )?);
    return Ok(names);
}

/// What:
///  The names of every reference Git lists for this repository,
///  the ones it keeps per worktree among them.
/// Why:
///  The names that outlive a removal are the references outside the per-worktree namespaces,
///  and Git's own expiry is asked about one reference at a time,
///  so a log is asked about only where the reference it belongs to is one Git names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function referenceNames(context, root): string[]; // throws the reason
/// ```
fn reference_names(
    context: &GitContext,
    root: &Path,
) -> Result<Vec<String>, String> {
    let arguments: Vec<OsString> = [
        OsString::from("for-each-ref"),
        OsString::from("--format=%(refname)"),
    ]
    .to_vec();
    let request: GitRequest = GitRequest {
        cwd: root.to_path_buf(),
        arguments,
        without_prefix: true,
        ..GitRequest::default()
    };
    let output: GitOutput = run_git(context, &request).map_err(|error| {
        return format!("nothing proves which references this repository names ({error})");
    })?;
    if output.code != Some(0) {
        return Err(format!(
            "nothing proves which references this repository names ({})",
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ));
    }
    let mut names: Vec<String> = Vec::new();
    for line in String::from_utf8_lossy(output.stdout.as_slice()).lines() {
        let name: &str = line.trim();
        if name.is_empty() {
            continue;
        }
        names.push(name.to_owned());
    }
    return Ok(names);
}

/// What:
///  The objects the common Git directory's reflogs name in the entries Git's own expiry keeps.
/// Why:
///  Git's collection keeps what a reflog names,
///  and the reflog of a branch is where the commits an amend or a rebase took off it stay named.
///  An entry's own time decides that,
///  not the shape of its line:
///  the collection takes every entry older than the repository's `gc.reflogExpire`,
///  and every entry older than its `gc.reflogExpireUnreachable` whose object nothing reaches,
///  so such an entry is no name a collection keeps however plainly it names an object.
///  Git answers that question itself,
///  entry by entry,
///  so neither of those settings and no default of Git is typed here,
///  and a value the repository gives one reference by a pattern is Git's to apply.
///  The worktree's own logs are not read here:
///  they are in its own Git directory and die with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function survivingLogNames(context, commonDir, references): string[]; // throws the reason
/// ```
fn surviving_log_names(
    context: &GitContext,
    common_dir: &Path,
    references: &[String],
) -> Result<Vec<String>, String> {
    let logs: Vec<OneLog> = the_logs_of_the_common_directory(common_dir)?;
    let mut asked: Vec<&str> = Vec::new();
    let mut messages: Vec<&str> = Vec::new();
    let mut askable: Vec<bool> = Vec::new();
    let mut read_whole: bool = true;
    for one in logs.iter() {
        // What:     whether Git can be asked about this log.
        // Why:      `reflog expire` is asked by reference name, and a log whose reference is gone is no name to ask.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const askableHere = gitNamesThisReference(one.reference, references);
        // ```
        let askable_here: bool = git_names_this_reference(one.reference.as_str(), references);
        askable.push(askable_here);
        if !askable_here {
            continue;
        }
        asked.push(one.reference.as_str());
        for entry in one.entries.iter() {
            messages.push(entry.message.as_str());
        }
        read_whole = read_whole && !one.holds_a_line_this_program_does_not_read;
    }
    // What:     whether every complete line of every log Git is asked about is one this program read.
    // Why:      Git reads no more entries of a log than its lines,
    //           so an answer about as many entries as this program read over logs it read whole is about these very
    //           entries, one log at a time;
    //           a log holding a line this program skipped could hide the entry an answer belongs to, and no log entry
    //           then counts, so the worktree stays for anything only a log names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!readWhole) return [];
    // ```
    if !read_whole {
        return Ok(Vec::new());
    }
    let answers: Option<Vec<bool>> = if asked.is_empty() {
        Some(Vec::new())
    } else {
        the_entries_git_keeps(context, common_dir, asked.as_slice(), messages.as_slice())?
    };
    let Some(kept) = answers else {
        // What:     no entry of a log counts, because Git answered about other lines than this program read.
        // Why:      which entry an answer belongs to is then not proven, and counting an entry Git did not read would
        //           delete the only name of an object, so the worktree stays for anything only a log names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [];
        // ```
        return Ok(Vec::new());
    };
    // What:     the same logs read again once Git has answered,
    //           which have to be the logs this program read before it asked.
    // Why:      a log a concurrent writer rewrote between the two reads would otherwise pair Git's answer with an entry
    //           it never judged, and that could count a name the collection keeps nothing for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (theLogsOfTheCommonDirectory(commonDir) !== logs) return [];
    // ```
    let again: Vec<OneLog> = the_logs_of_the_common_directory(common_dir)?;
    if again != logs {
        return Ok(Vec::new());
    }
    let mut decisions: std::vec::IntoIter<bool> = kept.into_iter();
    let mut names: Vec<String> = Vec::new();
    for (one, askable_here) in logs.iter().zip(askable) {
        for entry in one.entries.iter() {
            // What:     a log Git was not asked about names nothing a collection is proven to keep.
            // Why:      dropping a name Git does keep costs the worktree a removal,
            //           while counting one it does not keep would delete the only name of an object.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!askableHere) continue;
            // ```
            if !askable_here {
                continue;
            }
            let Some(git_keeps_it) = decisions.next() else {
                return Err(String::from(
                    "nothing proves which of this repository's reflog entries outlive the worktree",
                ));
            };
            if !git_keeps_it {
                continue;
            }
            for object in [entry.old.as_str(), entry.new.as_str()] {
                if object.bytes().all(|byte| return byte == b'0') {
                    continue;
                }
                names.push(object.to_owned());
            }
        }
    }
    return Ok(names);
}

/// What:
///  The common Git directory's reflogs,
///  each with the reference Git knows it by and the entries Git reads in it.
/// Why:
///  Git's own expiry answers about one reference at a time and in a log's own order,
///  and a line says which two objects it named and what message it carries,
///  so the entries are kept beside their reference and in the order Git prints its answer in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLogsOfTheCommonDirectory(commonDir): OneLog[]; // throws the reason
/// ```
fn the_logs_of_the_common_directory(common_dir: &Path) -> Result<Vec<OneLog>, String> {
    let mut logs: Vec<OneLog> = Vec::new();
    for path in files_beneath(common_dir.join("logs").as_path()).map_err(|error| {
        return format!("nothing proves which logs outlive the worktree ({error})");
    })? {
        let Some(name) = path.file_name() else {
            continue;
        };
        // A file Git does not read as a reflog names nothing, and a killed Git leaves its lock behind.
        if !is_a_reflog_file_name(name.as_encoded_bytes()) {
            continue;
        }
        let Some(reference) = the_reference_a_log_belongs_to(common_dir, path.as_path()) else {
            continue;
        };
        let Ok(text) = crate::private_storage::read_regular_file(path.as_path(), NAME_RECORD_LIMIT)
        else {
            // A log this cannot read proves nothing, and the caller keeps the worktree: the answer below names none of
            // its objects, which would read as "nothing there".
            return Err(String::from(
                "a log of this repository cannot be read, so nothing proves which objects outlive the worktree",
            ));
        };
        let mut entries: Vec<OneLogEntry> = Vec::new();
        // What:     whether this log holds a complete line this program does not read as an entry.
        // Why:      Git reads no such line as an entry either, or reads it as one this program cannot name,
        //           so the count of entries this program read says nothing about the entries Git read there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let skipped = false;
        // ```
        let mut holds_a_line_this_program_does_not_read: bool = false;
        for line in complete_lines(text.as_slice()) {
            let Some((old, new)) = reflog_line_names(line) else {
                holds_a_line_this_program_does_not_read = true;
                continue;
            };
            entries.push(OneLogEntry {
                old,
                new,
                message: the_message_of_a_reflog_line(line),
            });
        }
        logs.push(OneLog {
            reference,
            entries,
            holds_a_line_this_program_does_not_read,
        });
    }
    return Ok(logs);
}

/// What:
///  The reference whose log the file at `path` is:
///  `HEAD` for `<common>/logs/HEAD`,
///  and `refs/heads/topic` for `<common>/logs/refs/heads/topic`.
/// Why:
///  Git is asked about a reference by its name,
///  and the name is the path below `logs` with the separator Git writes in a reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theReferenceALogBelongsTo(commonDir, '<common>/logs/refs/heads/topic') // 'refs/heads/topic'
/// ```
fn the_reference_a_log_belongs_to(
    common_dir: &Path,
    path: &Path,
) -> Option<String> {
    let Ok(relative) = path.strip_prefix(common_dir.join("logs")) else {
        return None;
    };
    let mut reference: String = String::new();
    for part in relative.components() {
        if !reference.is_empty() {
            reference.push('/');
        }
        reference.push_str(part.as_os_str().to_string_lossy().as_ref());
    }
    if reference.is_empty() {
        return None;
    }
    return Some(reference);
}

/// What:
///  Whether Git names the reference a log belongs to,
///  which is what lets its own expiry be asked about that log.
/// Why:
///  `git reflog expire` is asked by reference name and refuses one it cannot find,
///  while `HEAD` is no reference `for-each-ref` lists and is always there beside the references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gitNamesThisReference('HEAD', references) // true
/// ```
fn git_names_this_reference(
    reference: &str,
    references: &[String],
) -> bool {
    if reference == "HEAD" {
        return true;
    }
    return references
        .iter()
        .any(|one| return one.as_str() == reference);
}

/// What:
///  For each entry of the references named,
///  in the order they are named,
///  whether Git's own expiry keeps it,
///  or nothing when Git read other lines than this program did.
/// Why:
///  `git reflog expire --dry-run` prunes nothing and says of every entry it reads whether it would keep or prune it,
///  so the repository's own settings answer:
///  its `gc.reflogExpire` and its `gc.reflogExpireUnreachable`,
///  the defaults Git gives them,
///  and a value a pattern of the repository gives one reference,
///  none of which is a number this file may hold.
///  The question is asked of the common Git directory,
///  because the logs read here are the repository's and a worktree's own die with it.
///  Each answer is read against the message of the entry it is about,
///  so an answer about other lines than this program read is told apart from one about these,
///  which Git's own reader makes when it skips a line whose time it cannot read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theEntriesGitKeeps(context, commonDir, asked, messages): boolean[] | undefined; // throws the reason
/// ```
fn the_entries_git_keeps(
    context: &GitContext,
    common_dir: &Path,
    asked: &[&str],
    messages: &[&str],
) -> Result<Option<Vec<bool>>, String> {
    let mut arguments: Vec<OsString> = [
        OsString::from("--git-dir"),
        common_dir.as_os_str().to_os_string(),
        OsString::from("reflog"),
        OsString::from("expire"),
        OsString::from("--dry-run"),
        OsString::from("--verbose"),
    ]
    .to_vec();
    for reference in asked {
        arguments.push(OsString::from(*reference));
    }
    let request: GitRequest = GitRequest {
        cwd: common_dir.to_path_buf(),
        arguments,
        without_prefix: true,
        ..GitRequest::default()
    };
    let output: GitOutput = run_git(context, &request).map_err(|error| {
        return format!("nothing proves which reflog entries outlive the worktree ({error})");
    })?;
    if output.code != Some(0) {
        return Err(format!(
            "nothing proves which reflog entries outlive the worktree ({})",
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ));
    }
    let answer: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    return the_answers_git_gave(answer.as_str(), messages);
}

/// What:
///  The answers in one dry run's output,
///  one per entry of `messages`,
///  or nothing when the output is about other entries than those.
/// Why:
///  The reading is the whole of what ties an answer to an entry,
///  so it is one function a control can hand an answer of its own:
///  Git 2.56.1 writes `keep` for an entry it keeps,
///  `would prune` under `--all` and `prune` for a reference named on the command line for one it would prune,
///  and the message of the entry it judged after each of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theAnswersGitGave('keep commit: c1\n', ['commit: c1']): boolean[] | undefined; // throws the reason
/// ```
fn the_answers_git_gave(
    output: &str,
    messages: &[&str],
) -> Result<Option<Vec<bool>>, String> {
    let mut keeps: Vec<bool> = Vec::new();
    let mut said: Vec<&str> = Vec::new();
    for line in output.lines() {
        // What:     the entry a line of the answer is about, after the word that says what becomes of it.
        // Why:      both of Git's words for a prune are its dry run's own, and neither prunes anything here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const judged = line.startsWith('keep ') ? [true, line.slice(5)] : ...;
        // ```
        let judged: Option<(bool, &str)> = if let Some(rest) = line.strip_prefix("keep ") {
            Some((true, rest))
        } else if let Some(rest) = line.strip_prefix("would prune ") {
            Some((false, rest))
        } else if let Some(rest) = line.strip_prefix("prune ") {
            Some((false, rest))
        } else {
            None
        };
        let Some((kept, after_the_word)) = judged else {
            return Err(String::from(
                "nothing proves which reflog entries outlive the worktree, because one line of Git's answer is neither \
                 keeping nor pruning an entry",
            ));
        };
        // Git 2.56.1 writes one space after `keep` and two after a prune word, so the spaces are read past before the
        // message is compared with the one the entry itself carries.
        let message: &str = after_the_word.trim_start_matches(' ');
        keeps.push(kept);
        said.push(message);
    }
    // What:     whether the answer is about exactly the entries this program read, message for message.
    // Why:      an answer about a different number of entries, or about other messages, belongs to lines this program
    //           did not read, so no entry can be paired with it and none of them may count as a name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (said.length !== messages.length) return undefined;
    // if (said.some((message, index) => message !== messages[index])) return undefined;
    // ```
    if said.len() != messages.len() {
        return Ok(None);
    }
    for (index, message) in said.iter().enumerate() {
        if *message != messages[index] {
            return Ok(None);
        }
    }
    return Ok(Some(keeps));
}

/// What:
///  One entry of a reflog below the common Git directory:
///  the object its line leaves,
///  the object it moves to,
///  and the message Git reads in it.
/// Why:
///  The two objects are the names an entry holds,
///  and the message is what says which entry one of Git's answers is about,
///  because Git prints each answer beside the message of the entry it judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OneLogEntry = { old: string; new: string; message: string };
/// ```
#[derive(PartialEq)]
struct OneLogEntry {
    /// The object the entry's line leaves.
    old: String,
    /// The object the entry's line moves to.
    new: String,
    /// Every byte after the line's first tab,
    /// without the line's newline.
    message: String,
}

/// What:
///  One reflog below the common Git directory:
///  the reference Git knows it by,
///  and the entries Git reads in it.
/// Why:
///  Git's own expiry answers about one reference at a time,
///  so an entry is kept beside the reference it belongs to and its answer is read against it there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OneLog = { reference: string; entries: OneLogEntry[]; holdsALineThisProgramDoesNotRead: boolean };
/// ```
#[derive(PartialEq)]
struct OneLog {
    /// The name Git knows the reference by:
    /// `HEAD`,
    /// or `refs/heads/topic`.
    reference: String,
    /// The entries of its log,
    /// in the file's own order.
    entries: Vec<OneLogEntry>,
    /// Whether a complete line of it is one this program does not read as an entry.
    holds_a_line_this_program_does_not_read: bool,
}

/// What:
///  The message Git reads in a reflog line:
///  every byte after its first tab,
///  without the line's newline.
/// Why:
///  Git prints the message of the entry it judged beside its answer,
///  so the message is what proves which entry an answer belongs to;
///  a line of the older shape holds no tab and so no message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theMessageOfAReflogLine('aaa bbb Fixture <f@e> 1 +0000\tcommit: c1\n') // 'commit: c1'
/// ```
fn the_message_of_a_reflog_line(line: &[u8]) -> String {
    let body: &[u8] = line.strip_suffix(b"\n").unwrap_or(line);
    let Some(tab) = body.iter().position(|byte| return *byte == b'\t') else {
        return String::new();
    };
    return String::from_utf8_lossy(&body[tab + 1..]).into_owned();
}

/// What:
///  Whether Git reads a file of this name as a reflog.
/// Why:
///  Git's reflog iterator walks the files below `logs` and skips every one whose name is not a ref name
///  (`files_reflog_iterator_advance` in Git's `refs/files-backend.c` asks `check_refname_format(basename,
///  REFNAME_ALLOW_ONELEVEL)`),
///  so a lock file a killed Git left behind names nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAReflogFileName('HEAD') // true; isAReflogFileName('HEAD.lock') // false
/// ```
fn is_a_reflog_file_name(name: &[u8]) -> bool {
    if name.is_empty()
        || name[0] == b'.'
        || name.ends_with(b".")
        || name.ends_with(b".lock")
        || name == b"@"
    {
        return false;
    }
    let mut previous: u8 = 0;
    for byte in name {
        if byte.is_ascii_control() || *byte == b' ' || b"~^:?*[\\".contains(byte) {
            return false;
        }
        if (previous == b'.' && *byte == b'.') || (previous == b'@' && *byte == b'{') {
            return false;
        }
        previous = *byte;
    }
    return true;
}

/// What:
///  The lines of a text that end in a newline,
///  which are the ones Git reads.
/// Why:
///  Git's reflog reader skips a last line that has no newline
///  (`show_one_reflog_ent` in Git's `refs/files-backend.c`),
///  so a file writing its last line names nothing yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// completeLines('a\nb') // ['a\n']
/// ```
fn complete_lines(text: &[u8]) -> Vec<&[u8]> {
    let mut lines: Vec<&[u8]> = Vec::new();
    let mut rest: &[u8] = text;
    while let Some(end) = rest.iter().position(|byte| return *byte == b'\n') {
        lines.push(&rest[..=end]);
        rest = &rest[end + 1..];
    }
    return lines;
}

/// What:
///  The two object names of one reflog line,
///  when Git reads that line as a reflog entry.
/// Why:
///  Git writes `old new name <email> time zone<TAB>message` and reads only a line of that shape,
///  so a line of any other shape names nothing and is skipped rather than refused:
///  a torn last line is what a log of a busy worktree ends with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reflogLineNames('aaa... bbb... Fixture <f@e> 1700000000 +0000\tx\n') // [old, new]
/// ```
fn reflog_line_names(line: &[u8]) -> Option<(String, String)> {
    let body: &[u8] = line.strip_suffix(b"\n")?;
    let (old, after_old) = take_a_reflog_name(body)?;
    let (new, rest) = take_a_reflog_name(after_old)?;
    // The ident ends at its first `>`, which the space before the time follows.
    let at: usize = rest.iter().position(|byte| return *byte == b'>')?;
    let after_ident: &[u8] = rest.get(at + 1..)?.strip_prefix(b" ")?;
    // The time is a decimal number, and the zone a sign and four digits.
    let digits: usize = after_ident
        .iter()
        .position(|byte| return !byte.is_ascii_digit())?;
    if digits == 0 {
        return None;
    }
    let after_time: &[u8] = after_ident.get(digits..)?.strip_prefix(b" ")?;
    let sign: &[u8] = after_time.get(..1)?;
    if sign != b"+" && sign != b"-" {
        return None;
    }
    let zone: &[u8] = after_time.get(1..4 + 1)?;
    if !zone.iter().all(|byte| return byte.is_ascii_digit()) {
        return None;
    }
    return Some((old, new));
}

/// What:
///  One object name at the start of these bytes and the space after it,
///  or nothing.
/// Why:
///  A reflog line begins with two object names of the repository's kind,
///  each followed by one space,
///  and the longer kind is tried first so a name of the shorter kind is never read as one of the longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// takeAReflogName(`${'a'.repeat(40)} rest`) // ['aaa...', ' rest']
/// ```
fn take_a_reflog_name(bytes: &[u8]) -> Option<(String, &[u8])> {
    for digits in [SHA256_DIGITS, SHA1_DIGITS] {
        if bytes.len() <= digits || bytes[digits] != b' ' {
            continue;
        }
        let name: &[u8] = &bytes[..digits];
        if !name.iter().all(|byte| return byte.is_ascii_hexdigit()) {
            continue;
        }
        let text: &str = std::str::from_utf8(name).ok()?;
        return Some((as_git_prints_an_object_name(text), &bytes[digits + 1..]));
    }
    return None;
}

/// What:
///  An object name written the way Git writes every name it prints,
///  for every comparison this question makes.
/// Why:
///  Git prints object names in small hexadecimal letters,
///  while a record Git wrote may hold the same name in capitals,
///  and Git itself reads both as the same object:
///  a text comparison dropped such a commit,
///  the removal went ahead,
///  and a collection took it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asGitPrintsAnObjectName = (name) => name.toLowerCase();
/// ```
fn as_git_prints_an_object_name(name: &str) -> String {
    return name.to_ascii_lowercase();
}

/// What:
///  Whether two object names are the same object,
///  whatever case each was written in.
/// Why:
///  This is the comparison Git makes of two names,
///  and it is used wherever a name read from a file meets a name Git printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theSameObjectName(one, other) // one.toLowerCase() === other.toLowerCase()
/// ```
fn the_same_object_name(
    one: &str,
    other: &str,
) -> bool {
    return one.eq_ignore_ascii_case(other);
}

/// What:
///  Whether `word` has the shape of an object name in this kind of repository.
/// Why:
///  Git writes SHA-1 names of forty digits and SHA-256 names of sixty-four,
///  and any other word in a record is text a person wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAnObjectName = (word) => (word.length === 40 || word.length === 64) && /^[0-9a-f]+$/.test(word);
/// ```
fn is_an_object_name(word: &str) -> bool {
    let digits: usize = word.len();
    return (digits == SHA1_DIGITS || digits == SHA256_DIGITS)
        && word.bytes().all(|byte| return byte.is_ascii_hexdigit());
}

/// What:
///  Every file below `directory`,
///  in a stable order,
///  or nothing when the directory is not there.
/// Why:
///  The logs and the records of an operation sit at a depth Git chose,
///  and a worktree that never made one has no directory at all,
///  which is no reason to refuse anything.
///  Any other failure of the look may hide a log that names a commit,
///  so it is the reason the removal stops rather than a name quietly passed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesBeneath(directory): string[]; // throws the reason a directory could not be read
/// ```
fn files_beneath(directory: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut found: Vec<PathBuf> = Vec::new();
    let listing = match std::fs::read_dir(directory) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(found),
        // A path that is no directory holds no file, and is no reason to refuse.
        Err(error) if error.kind() == std::io::ErrorKind::NotADirectory => return Ok(found),
        Err(error) => return Err(error),
    };
    let mut entries: Vec<(OsString, PathBuf)> = Vec::new();
    for listed in listing {
        let entry: std::fs::DirEntry = listed?;
        let path: PathBuf = entry.path();
        entries.push((entry.file_name(), path));
    }
    // A stable order, so one record's sentence comes before another's however the directory is listed.
    entries.sort();
    for (_, path) in entries {
        match std::fs::symlink_metadata(path.as_path()) {
            Ok(metadata) if metadata.is_dir() => found.append(&mut files_beneath(path.as_path())?),
            Ok(_) => found.push(path),
            // A name that went between the listing and this look names no file, and any other failure may hide a log
            // that names a commit.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        }
    }
    return Ok(found);
}

/// What:
///  The sentence for one object a removal would leave named by nothing.
/// Why:
///  A person decides about their own commit,
///  so the sentence names the object,
///  what names it now,
///  why that dies with the removal,
///  and the one command that gives it a name that outlives the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sentence(root, held) // 'its detached HEAD names the commit 0f1af2e0f295, ...'
/// ```
fn sentence(
    root: &Path,
    held: &Held,
) -> String {
    let short: &str = &held.object[..SHOWN_DIGITS.min(held.object.len())];
    // The path is quoted where it enters the command the person copies: a path with a space, a quote, a dollar sign
    // or a line break otherwise turns that command into another one.
    let quoted: String = crate::shell_quote::shell_quote(root.as_os_str().as_encoded_bytes());
    // The word a person chooses is a value the command names, so it is built through the one helper that ends the
    // command's options before it: a name that begins with a dash otherwise becomes another option of `git branch`.
    let named: String =
        crate::shell_quote::operand_after_the_end_of_options(b"<a name you choose>");
    if held.kind == "commit" {
        // What:     the sentence for a commit no name that outlives the worktree reaches.
        // Why:      a branch is the name Git can hold for a commit, and the command that makes one is the way forward.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${holder} names the commit ${short}, ...`;
        // ```
        return format!(
            "{} names the commit {short}, and no name that outlives the worktree reaches it, so a removal would delete \
             the only name it has and `git gc --prune=now` would take it. Give it a name of your own first, with `git branch \
             {named} {short}` run in {quoted}, then remove the worktree again",
            held.holder
        );
    }
    // What:     the sentence for an object that is no commit.
    // Why:      reachability answers for a commit alone, so the object is kept as it stands and a tag is the one name
    //           Git can hold for a tree or a blob.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${holder} names the ${kind} ${short}, ...`;
    // ```
    return format!(
        "{} names the {kind} {short}, which is no commit and which nothing proves outlives the removal. Give it a name \
         of your own first, with `git tag {named} {short}` run in {quoted} (a tag may name an object of that kind), then \
         remove the worktree again",
        held.holder,
        kind = held.kind,
    );
}

/// The controls of this question stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_keeps_git_work_tests.rs"]
mod tests;

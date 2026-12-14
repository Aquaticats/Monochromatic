//! The unit tests of the check of every locked entry:
//! what pnpm's install does to a lockfile unless `trustLockfile` is set.

use std::cell::{
    Cell,
    RefCell,
};
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::fs;

use monochromatic_dependency_catalog::{
    Settings,
    TrustPolicy,
};

use crate::checks::CheckOutcome;
use crate::constants::{
    LOCKFILE_NAME,
    MANIFEST_NAME,
};
use crate::crates::{
    CATALOG_ROOT_CRATE_DIR,
    LockSnapshot,
    locked_crate_dirs,
    read_locks,
};
use crate::git_base::LockBaseRead;
use crate::http::RegistryError;
use crate::policy::VersionRecord;
use crate::registry::Registry;
use crate::test_scratch::scratch;
use crate::verify::{
    BaseComparisonFailure,
    verify_added_since_base,
    verify_added_since_base_outcome,
    verify_locked_entries,
};

const REGISTRY: &str = "registry+https://github.com/rust-lang/crates.io-index";

fn settings() -> Settings {
    return Settings {
        catalog_prune: false,
        minimum_release_age: 0,
        minimum_release_age_exclude: Vec::new(),
        minimum_release_age_exclude_prune: false,
        minimum_release_age_ignore_missing_time: true,
        minimum_release_age_strict: true,
        trust_policy: TrustPolicy::NoDowngrade,
        trust_policy_exclude: Vec::new(),
        trust_policy_exclude_prune: false,
        trust_policy_ignore_after: None,
        trust_lockfile: false,
    };
}

/// A registry that counts its history lookups.
struct CountingRegistry {
    lookups: Cell<u32>,
}

impl Registry for CountingRegistry {
    fn pubtimes(
        &self,
        _name: &str,
    ) -> Result<BTreeMap<String, String>, RegistryError> {
        return Ok(BTreeMap::new());
    }
    fn yanked(
        &self,
        _name: &str,
    ) -> Result<BTreeSet<String>, RegistryError> {
        return Ok(BTreeSet::new());
    }
    fn history(
        &self,
        _name: &str,
        _versions: &[String],
    ) -> Result<Vec<VersionRecord>, RegistryError> {
        self.lookups.set(self.lookups.get() + 1);
        let trusted = VersionRecord {
            num: "1.0.0".to_string(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            publisher_id: String::new(),
            trustpub_repository: "o/r".to_string(),
            repository: String::new(),
        };
        let downgraded = VersionRecord {
            num: "1.0.1".to_string(),
            created_at: "2026-02-01T00:00:00Z".to_string(),
            publisher_id: "9".to_string(),
            trustpub_repository: String::new(),
            repository: String::new(),
        };
        return Ok(vec![trusted, downgraded]);
    }
    fn owners(
        &self,
        _name: &str,
    ) -> Result<BTreeSet<String>, RegistryError> {
        return Ok(BTreeSet::new());
    }
}

/// The lockfile text of one registry version.
fn lockfile_text(
    name: &str,
    version: &str,
) -> String {
    return format!(
        "version = 4\n\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\nsource = \"{REGISTRY}\"\n"
    );
}

/// A snapshot of the lockfile at `crate_dir`,
/// holding the registry version `name@version`.
fn snapshot_holding(
    crate_dir: &str,
    name: &str,
    version: &str,
) -> LockSnapshot {
    return LockSnapshot {
        crate_dir: crate_dir.to_string(),
        source: lockfile_text(name, version),
    };
}

fn snapshot(version: &str) -> LockSnapshot {
    return snapshot_holding("package/v/one", "dep", version);
}

/// A registry that writes down every answer it is asked for,
/// whichever of its five entry points asks,
/// and answers as `CountingRegistry` does.
/// Why:
/// One counter that watches only the history cannot show that a check never started:
/// the trust check warms the history cache first,
/// and another entry point could be asked before that one.
/// The names it was asked about also show which crates a probe covered.
struct RecordingRegistry {
    asked: RefCell<Vec<String>>,
    answers: CountingRegistry,
}

impl Registry for RecordingRegistry {
    fn pubtimes(
        &self,
        name: &str,
    ) -> Result<BTreeMap<String, String>, RegistryError> {
        self.asked.borrow_mut().push(format!("pubtimes:{name}"));
        return self.answers.pubtimes(name);
    }
    fn yanked(
        &self,
        name: &str,
    ) -> Result<BTreeSet<String>, RegistryError> {
        self.asked.borrow_mut().push(format!("yanked:{name}"));
        return self.answers.yanked(name);
    }
    fn history(
        &self,
        name: &str,
        versions: &[String],
    ) -> Result<Vec<VersionRecord>, RegistryError> {
        self.asked.borrow_mut().push(format!("history:{name}"));
        return self.answers.history(name, versions);
    }
    fn owners(
        &self,
        name: &str,
    ) -> Result<BTreeSet<String>, RegistryError> {
        self.asked.borrow_mut().push(format!("owners:{name}"));
        return self.answers.owners(name);
    }
    fn prefetch(
        &self,
        names: &BTreeSet<String>,
    ) -> Result<(), RegistryError> {
        for name in names {
            self.asked.borrow_mut().push(format!("prefetch:{name}"));
        }
        return self.answers.prefetch(names);
    }
}

#[test]
fn every_locked_version_is_checked_not_only_the_ones_added_since_a_base() {
    let root = scratch();
    let registry: CountingRegistry = CountingRegistry {
        lookups: Cell::new(0),
    };

    let problems =
        verify_locked_entries(root.path(), &[snapshot("1.0.1")], &settings(), &registry, 0)
            .expect("verifies");

    assert_eq!(problems.len(), 1);
    assert!(problems[0].contains("dep@1.0.1 has trust level 1"));
}

#[test]
fn a_passing_lockfile_is_remembered_and_costs_no_lookup_the_next_time() {
    let root = scratch();
    let registry: CountingRegistry = CountingRegistry {
        lookups: Cell::new(0),
    };

    assert!(
        verify_locked_entries(root.path(), &[snapshot("1.0.0")], &settings(), &registry, 0)
            .expect("verifies")
            .is_empty()
    );
    let after_first: u32 = registry.lookups.get();
    assert!(
        verify_locked_entries(root.path(), &[snapshot("1.0.0")], &settings(), &registry, 0)
            .expect("verifies")
            .is_empty()
    );

    assert!(after_first > 0);
    assert_eq!(
        registry.lookups.get(),
        after_first,
        "the second call asked the registry again"
    );
}

#[test]
fn a_failing_lockfile_is_never_remembered() {
    let root = scratch();
    let registry: CountingRegistry = CountingRegistry {
        lookups: Cell::new(0),
    };

    verify_locked_entries(root.path(), &[snapshot("1.0.1")], &settings(), &registry, 0)
        .expect("verifies");
    let after_first: u32 = registry.lookups.get();
    let again = verify_locked_entries(root.path(), &[snapshot("1.0.1")], &settings(), &registry, 0)
        .expect("verifies");

    assert_eq!(again.len(), 1);
    assert!(registry.lookups.get() > after_first);
}

#[test]
fn a_changed_lockfile_or_a_changed_policy_is_checked_again() {
    let root = scratch();
    let registry: CountingRegistry = CountingRegistry {
        lookups: Cell::new(0),
    };
    verify_locked_entries(root.path(), &[snapshot("1.0.0")], &settings(), &registry, 0)
        .expect("verifies");
    let after_first: u32 = registry.lookups.get();

    verify_locked_entries(root.path(), &[snapshot("1.0.1")], &settings(), &registry, 0)
        .expect("verifies");
    let after_new_lock: u32 = registry.lookups.get();
    let mut stricter: Settings = settings();
    stricter.trust_policy_exclude = vec!["other".to_string()];
    verify_locked_entries(root.path(), &[snapshot("1.0.0")], &stricter, &registry, 0)
        .expect("verifies");

    assert!(after_new_lock > after_first);
    assert!(registry.lookups.get() > after_new_lock);
}

#[test]
fn since_the_base_only_versions_no_lockfile_held_there_are_checked() {
    let root = scratch();
    let registry: CountingRegistry = CountingRegistry {
        lookups: Cell::new(0),
    };
    let current: LockSnapshot = snapshot("1.0.1");
    let base_with_it: String = snapshot("1.0.1").source;
    let base_without_it: String = snapshot("1.0.0").source;
    let _ = root;

    let held = verify_added_since_base(
        std::slice::from_ref(&current),
        &|_dir| {
            return LockBaseRead::Text(base_with_it.clone());
        },
        &settings(),
        &registry,
        0,
    )
    .expect("verifies");
    let lookups_when_held: u32 = registry.lookups.get();
    let new = verify_added_since_base(
        std::slice::from_ref(&current),
        &|_dir| {
            return LockBaseRead::Text(base_without_it.clone());
        },
        &settings(),
        &registry,
        0,
    )
    .expect("verifies");

    assert!(held.is_empty());
    assert_eq!(
        lookups_when_held, 0,
        "a version the base held costs no registry lookup"
    );
    assert_eq!(new.len(), 1);
    assert!(new[0].contains("dep@1.0.1 has trust level 1"));
}

#[test]
fn since_the_base_a_lockfile_absent_there_counts_as_new_in_full() {
    let registry: CountingRegistry = CountingRegistry {
        lookups: Cell::new(0),
    };

    let problems = verify_added_since_base(
        &[snapshot("1.0.1")],
        &|_dir| {
            // `LockBaseRead::Absent`: the base holds no lockfile for that crate root, which reads as the empty text.
            return LockBaseRead::Absent;
        },
        &settings(),
        &registry,
        0,
    )
    .expect("verifies");

    assert_eq!(problems.len(), 1);
}

/// Issue 6555:
/// a base's lockfile nobody could read is not checked as a lockfile the base does not hold.
/// The absent case above judges every version in the lockfile;
/// this one refuses before any version is judged,
/// because a finding invented against a base nobody read is what refused a build whose own package had not changed.
#[test]
fn since_the_base_a_lockfile_that_could_not_be_read_refuses_instead_of_being_checked_as_absent() {
    let registry: CountingRegistry = CountingRegistry {
        lookups: Cell::new(0),
    };

    let refused: String = verify_added_since_base(
        &[snapshot("1.0.1")],
        &|_dir| {
            // `LockBaseRead::Unreadable`: the read of the base's lockfile did not answer, and a line beside it said why.
            return LockBaseRead::Unreadable;
        },
        &settings(),
        &registry,
        0,
    )
    .expect_err("a base whose lockfile nobody read refuses");

    assert!(refused.contains("could not be read"), "{refused}");
    assert_eq!(
        registry.lookups.get(),
        0,
        "no version of a lockfile nobody read at the base was looked up"
    );
}

/// A crate whose folder is the catalog root reaches this line with an empty crate dir,
/// which is how the update hands that layout over,
/// and a sentence that printed it as it stands named no crate root at all
/// (`AGENTS.md` rule `DGT`).
/// The refusal must name the crate root,
/// and it must not leave the place where the name goes blank.
#[test]
fn a_line_that_names_the_catalog_root_names_it() {
    // `let mut`: a binding that may change.
    // Typed binding: `at_the_root: LockSnapshot`.
    let mut at_the_root: LockSnapshot = snapshot("1.0.1");
    // Constructor `String::new()`: an empty owned collection or a boxed value.
    // What: the empty text is the crate dir of a crate whose folder is the catalog root.
    // Why: this control is about that one layout and no other.
    at_the_root.crate_dir = String::new();
    // What: `std::slice::from_ref(&value)` borrows one value as a one-item slice without cloning it.
    // Why: the call takes a list of snapshots and this control has exactly one.
    let refused: String = verify_added_since_base(
        std::slice::from_ref(&at_the_root),
        &|_dir| {
            // `LockBaseRead::Unreadable`: the read of the base's lockfile did not answer, and a line beside it said why.
            return LockBaseRead::Unreadable;
        },
        &settings(),
        &CountingRegistry {
            lookups: Cell::new(0),
        },
        0,
    )
    .expect_err("a base whose lockfile nobody read refuses");
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        refused.contains("for the crate root ., so no version new since the base"),
        "the refusal does not name the crate root of a crate whose folder is the catalog root: {refused}"
    );
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        !refused.contains("for the crate root ,"),
        "the refusal leaves the crate root blank: {refused}"
    );
}

/// A lockfile whose crate's folder is the catalog root is discovered as `.`,
/// read from the repository's top,
/// and checked under the policy like any other:
/// its versions are looked up,
/// and the finding names the release the policy refuses.
#[test]
fn a_lockfile_of_a_crate_at_the_catalog_root_is_checked_under_the_policy() {
    let root = scratch();
    fs::write(
        root.path().join(MANIFEST_NAME),
        "[package]\nname = \"fixture\"\nversion = \"0.0.0\"\n",
    )
    .expect("the root manifest");
    fs::write(
        root.path().join(LOCKFILE_NAME),
        snapshot("1.0.1").source_text(),
    )
    .expect("the root lockfile");
    let found: Vec<String> = locked_crate_dirs(root.path()).expect("the discovery reads the tree");
    let snapshots: Vec<LockSnapshot> = read_locks(root.path(), &found).expect("the lockfiles read");
    let registry: CountingRegistry = CountingRegistry {
        lookups: Cell::new(0),
    };

    let problems = verify_locked_entries(root.path(), &snapshots, &settings(), &registry, 0)
        .expect("verifies");

    assert_eq!(found, vec![CATALOG_ROOT_CRATE_DIR.to_string()]);
    assert_eq!(registry.lookups.get(), 1);
    assert_eq!(problems.len(), 1);
    assert!(
        problems[0].contains("dep@1.0.1 has trust level 1"),
        "{problems:?}"
    );
}

/// The base lockfile of the crate at the catalog root is read for that crate root,
/// which the reader is asked for as `.`,
/// and the line that names a base nobody could read names it as `.` alone.
#[test]
fn the_base_lockfile_of_a_crate_at_the_catalog_root_is_read_for_the_catalog_root() {
    // Typed binding: `at_the_root: LockSnapshot`.
    let mut at_the_root: LockSnapshot = snapshot("1.0.1");
    at_the_root.crate_dir = CATALOG_ROOT_CRATE_DIR.to_string();
    // What: `asked` records every crate root the base reader is asked about.
    // Why: the crate dir the discovery gives must be the one the reader receives.
    let asked: RefCell<Vec<String>> = RefCell::new(Vec::new());

    let refused: String = verify_added_since_base(
        std::slice::from_ref(&at_the_root),
        &|crate_dir| {
            asked.borrow_mut().push(crate_dir.to_string());
            return LockBaseRead::Unreadable;
        },
        &settings(),
        &CountingRegistry {
            lookups: Cell::new(0),
        },
        0,
    )
    .expect_err("a base whose lockfile nobody read refuses");

    assert_eq!(asked.borrow().as_slice(), [CATALOG_ROOT_CRATE_DIR]);
    assert!(
        refused.contains("for the crate root ., so no version new since the base"),
        "the refusal does not name the crate root of a crate whose folder is the catalog root: {refused}"
    );
    assert!(
        !refused.contains("for the crate root ./,"),
        "the refusal names the crate root with a prefix: {refused}"
    );
}

/// A registry whose one release was published three hours before the fixed clock.
struct YoungRegistry;

impl Registry for YoungRegistry {
    fn pubtimes(
        &self,
        _name: &str,
    ) -> Result<BTreeMap<String, String>, RegistryError> {
        // What:     `Ok(value)` and `Err(error)` build the two variants of `Result<T, E>`, Rust's success-or-failure value (siblings: `Option<T>`, a value or nothing; a TS function that throws has no value form of this).
        // Why:      Failure is returned as an ordinary value, so the caller must handle or forward it; nothing is thrown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Ok(value)  is  return value;
        // // Err(error) is  throw error;   (the caller sees it as a returned value)
        // ```
        // What:     `.to_string()` (also `.to_owned()`, `String::from`) copies borrowed or displayable text into a new owned `String` (sibling: `&str`, a borrowed view that owns nothing).
        // Why:      A struct field or a returned value must own its text because it may outlive the place the text came from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // String(value)  // JS strings are always owned values
        // ```
        return Ok(BTreeMap::from([(
            "1.0.0".to_string(),
            "2026-10-29T09:00:00Z".to_string(),
        )]));
    }
    fn yanked(
        &self,
        _name: &str,
    ) -> Result<BTreeSet<String>, RegistryError> {
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        // What:     `Vec::new()`, `String::new()` and `BTreeSet::new()` build an empty owned collection; `Box::new(x)` puts a value on the heap behind an owning pointer (siblings: `Rc`/`Arc`, shared ownership; here one owner is enough).
        // Why:      An empty collection is filled below, or a value of a trait type is stored behind one pointer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const list: string[] = [];   // or new Set() / new Map()
        // ```
        return Ok(BTreeSet::new());
    }
    fn history(
        &self,
        _name: &str,
        _versions: &[String],
    ) -> Result<Vec<VersionRecord>, RegistryError> {
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        // What:     A name ending in `!` is a macro: code that expands before compiling. `format!("..{}..", x)` builds a `String` from a template (a TS template literal); `eprintln!`/`println!` print a line to standard error/output; `vec![..]` builds a `Vec`; `matches!(v, Pattern)` tests a pattern.
        // Why:      Text building and printing are written as one call instead of string concatenation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // `..${x}..`   // template literal
        // console.error(text);   // eprintln!
        // [a, b]            // vec![a, b]
        // ```
        return Ok(vec![VersionRecord {
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            num: "1.0.0".to_string(),
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            created_at: "2026-10-29T09:00:00Z".to_string(),
            // Constructor `String::new()`: an empty owned collection or a boxed value.
            // What:     `String` is an owned, growable UTF-8 text; the sibling `&str` is a borrowed read-only view that owns nothing.
            // Why:      A returned value or a stored field must own its text, so `String` and not `&str`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // TS has one type for this: string
            // ```
            publisher_id: String::new(),
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            trustpub_repository: "o/r".to_string(),
            // Constructor `String::new()`: an empty owned collection or a boxed value.
            repository: String::new(),
        }]);
    }
    fn owners(
        &self,
        _name: &str,
    ) -> Result<BTreeSet<String>, RegistryError> {
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        // Constructor `BTreeSet::new()`: an empty owned collection or a boxed value.
        return Ok(BTreeSet::new());
    }
}

/// Delegated pick 2 (2026-11-03):
/// the release age and the trust policy both apply to the versions new since the base,
/// on the frozen path as on the local one.
#[test]
fn since_the_base_the_release_age_is_checked_as_well_as_the_trust() {
    // What:     `let mut x` declares a variable that can be reassigned or changed; plain `let x` is a constant binding (TS `const`).
    // Why:      The value is built up or replaced step by step below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let x = ...;   // plain Rust `let` is TS `const`
    // ```
    // What:     `let name: Type = value;` declares a variable with an explicit type, written after a colon, as in TS.
    // Why:      The type is stated so the reader sees what the value is without tracing the right-hand side.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name: Type = value;
    // ```
    let mut one_day: Settings = settings();
    one_day.minimum_release_age = 1_440;
    one_day.minimum_release_age_ignore_missing_time = false;
    // What:     `.unwrap_or(x)`, `.unwrap_or_default()` and `.unwrap_or_else(f)` take the value out of an `Option`/`Result` or use a fallback (a given value, the type's empty value, or the result of a function). `.unwrap()`/`.expect()` instead stop the program on absence.
    // Why:      A missing value or a failure becomes a deliberate default here instead of an error.
    // Gotcha:   `unwrap_or*` on a `Result` silently drops its error value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // value ?? fallback
    // ```
    // Typed binding: `now: i64`.
    // What:     Integer types are fixed width: `i32`/`i64` signed, `u32`/`u64` unsigned, `usize` as wide as a memory address (siblings of each other); there is no automatic widening.
    // Why:      The width matches the API the value comes from or goes to: `usize` for indexes and lengths, `i64` for milliseconds, `i32` for process exit codes, `u32` for process ids and counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS has one type for this: number
    // ```
    let now: i64 =
        crate::time_text::parse_rfc3339_millis("2026-10-29T12:00:00Z").expect("a fixed time");

    // What:     `|a, b| body` is a closure, an anonymous function (a TS arrow function); `|_|` ignores its argument. Closures can use variables from the enclosing function.
    // Why:      Short callbacks for iterator steps, error conversion and lazy defaults stay next to where they are used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // (a, b) => body
    // ```
    // What:     `&x` lends `x` read-only to the callee, `&mut x` lends it for changes; nothing is copied and the caller keeps ownership. `*x` reads through such a reference.
    // Why:      Large values (lists, texts, paths) are passed without copying and the callee cannot keep them.
    // Gotcha:   A borrow cannot outlive the value it points to; the compiler rejects code that would keep one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS passes objects by reference already; `&x` is just `x`, `&mut x` is `x` that the callee may mutate
    // ```
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    // Constructor `String::new()`: an empty owned collection or a boxed value.
    // What:     `Vec<T>` is an owned growable list; the siblings are `&[T]`, a borrowed view of a list, and `[T; N]`, a fixed-size array.
    // Why:      The list is built or returned here, so `Vec<T>` and not a borrowed slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS has one type for this: T[] / Set / Map / number
    // ```
    let problems = verify_added_since_base(
        &[snapshot("1.0.0")],
        &|_dir| {
            // `LockBaseRead::Absent`: the base holds no lockfile for that crate root, which reads as the empty text.
            return LockBaseRead::Absent;
        },
        &one_day,
        &YoungRegistry,
        now,
    )
    .expect("verifies");

    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(problems.len(), 1, "{problems:?}");
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(problems[0].contains("minimumReleaseAge"), "{problems:?}");
}

/// The lockfiles the two controls below compare with the base:
/// one root per crate,
/// each holding one registry version at `1.0.1` under a name of its own,
/// so a version that is new at one root is not new at another.
/// Why:
/// The comparison judges the union of every base lockfile,
/// so one shared crate name in five roots would hide which root's answer made a version new,
/// and these controls are about roots.
fn current_lockfiles() -> Vec<LockSnapshot> {
    return vec![
        snapshot_holding("package/zulu/one", "dep-zulu", "1.0.1"),
        snapshot_holding("package/alpha/one", "dep-alpha", "1.0.1"),
        // The catalog root's relative path is the empty text.
        snapshot_holding("", "dep-at-root", "1.0.1"),
        snapshot_holding("package/mike/one", "dep-mike", "1.0.1"),
        snapshot_holding("package/bravo/one", "dep-bravo", "1.0.1"),
    ];
}

/// Says that the comparison read every crate root of `snapshots` once and read no other.
/// Why:
/// The reads are compared as a sorted list,
/// not in the order they were asked,
/// because a comparison that reads its base in parallel may ask in any order.
/// A root read twice,
/// a root left unread and a root the mixture does not hold all fail here.
fn assert_every_root_read_once(
    read_roots: &RefCell<Vec<String>>,
    snapshots: &[LockSnapshot],
) {
    let mut read: Vec<String> = read_roots.borrow().clone();
    read.sort();
    let mut intended: Vec<String> = snapshots
        .iter()
        .map(|snapshot| return snapshot.crate_dir.clone())
        .collect();
    intended.sort();
    assert_eq!(
        read, intended,
        "the comparison read the crate roots {read:?}, where the mixture holds {intended:?}"
    );
}

/// A base whose reads give a mixture of answers is refused,
/// and the refusal names only the crate roots whose reads did not answer,
/// one line each,
/// in the order the comparison was handed them.
/// The roots whose reads answered,
/// one holding the version the current lockfile holds and one holding no lockfile at all,
/// are not diagnosed,
/// and no registry check starts on a comparison read only in part.
/// Why:
/// The comparison reads the base's lockfiles,
/// and in the work this control precedes it may read them in
/// parallel:
/// a line naming another root's crate root,
/// a missing line,
/// a line about a root whose read answered,
/// and a registry finding against a base nobody finished reading are what a person must never see.
/// The read order is not asserted,
/// because a parallel read may ask in any order;
/// the diagnosis order is,
/// because that is the order a person reads.
/// The owner chose the unreadable answer for a read that does not answer on 2026-12-11
/// (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`,
/// "Read the base lockfile only when Git can answer").
#[test]
fn a_base_whose_reads_mix_answers_diagnoses_only_the_unreadable_roots_in_request_order() {
    let snapshots: Vec<LockSnapshot> = current_lockfiles();
    let read_roots: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let registry: RecordingRegistry = RecordingRegistry {
        asked: RefCell::new(Vec::new()),
        answers: CountingRegistry {
            lookups: Cell::new(0),
        },
    };

    let failure: BaseComparisonFailure = verify_added_since_base_outcome(
        &snapshots,
        &|crate_dir| {
            read_roots.borrow_mut().push(crate_dir.to_string());
            return match crate_dir {
                // The read did not answer, and this control is about the roots that say so.
                "package/zulu/one" => LockBaseRead::Unreadable,
                // The base holds this root's lockfile, and it holds the version the current one holds.
                "package/alpha/one" => LockBaseRead::Text(lockfile_text("dep-alpha", "1.0.1")),
                // The catalog root's read did not answer either.
                "" => LockBaseRead::Unreadable,
                // The base holds no lockfile at that root, so every version in the current one counts as new.
                "package/mike/one" => LockBaseRead::Absent,
                // The last read that did not answer.
                "package/bravo/one" => LockBaseRead::Unreadable,
                other => {
                    panic!("the comparison read the crate root {other}, which the mixture does not hold")
                }
            };
        },
        &settings(),
        &registry,
        0,
    )
    .expect_err("a base whose three reads did not answer");

    assert_every_root_read_once(&read_roots, &snapshots);

    let diagnosed: String = match failure {
        BaseComparisonFailure::Unreadable(text) => text,
        BaseComparisonFailure::Versions(text) => panic!(
            "a base whose reads did not answer is answered as a lockfile or registry failure, not as an unreadable base: {text}"
        ),
    };

    // The crate roots whose reads did not answer, in the order the comparison was handed them.
    // The catalog root is named `.` as a person reads it, though its relative path is the empty text.
    let expected: [&str; 3] = [
        "package/zulu/one",
        CATALOG_ROOT_CRATE_DIR,
        "package/bravo/one",
    ];
    let lines: Vec<&str> = diagnosed.lines().collect();
    assert_eq!(
        lines.len(),
        expected.len(),
        "the refusal does not carry one line per crate root whose read did not answer: {diagnosed}"
    );
    for (line, crate_root) in lines.iter().copied().zip(expected) {
        assert!(
            line.contains(&format!(
                "for the crate root {crate_root}, so no version new since the base"
            )),
            "the refusal does not name the crate root {crate_root}: {line}"
        );
    }

    // A root whose read answered is not diagnosed, in either of its two answers.
    for answered in ["package/alpha/one", "package/mike/one"] {
        assert!(
            !diagnosed.contains(answered),
            "the refusal diagnoses the crate root {answered}, whose read of the base answered: {diagnosed}"
        );
    }

    // What: every answer the registry was asked for, whichever of its entry points asked.
    // Why: a check that starts asks the registry something before a finding exists,
    // so a refusal that checks nothing asks it nothing.
    let asked: Vec<String> = registry.asked.borrow().clone();
    assert!(
        asked.is_empty(),
        "a registry check started on a comparison whose base was read only in part: {asked:?}"
    );
}

/// The same mixture with every read answered:
/// the registry is asked about exactly the crates whose locked version no base lockfile holds,
/// its findings name each of them,
/// and the versions two base lockfiles hold cost no lookup.
/// Why:
/// A refusal over an unreadable base must not read as the mixture reaching no registry check by itself:
/// the catalog root at the empty relative path,
/// one absent lockfile and the lockfiles new since the base all reach the registry here,
/// so the refusal above can come only from the reads that did not answer.
#[test]
fn a_base_whose_reads_all_answer_probes_the_registry_for_the_versions_new_since_it() {
    let snapshots: Vec<LockSnapshot> = current_lockfiles();
    let read_roots: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let registry: RecordingRegistry = RecordingRegistry {
        asked: RefCell::new(Vec::new()),
        answers: CountingRegistry {
            lookups: Cell::new(0),
        },
    };

    let outcome: CheckOutcome = verify_added_since_base_outcome(
        &snapshots,
        &|crate_dir| {
            read_roots.borrow_mut().push(crate_dir.to_string());
            return match crate_dir {
                // The base holds this root's lockfile at an older version, so the current one is new here.
                "package/zulu/one" => LockBaseRead::Text(lockfile_text("dep-zulu", "1.0.0")),
                // The base holds the version the current lockfile holds, so nothing is new here.
                "package/alpha/one" => LockBaseRead::Text(lockfile_text("dep-alpha", "1.0.1")),
                // The catalog root's lockfile is newer than the base's, so its version is new as well.
                "" => LockBaseRead::Text(lockfile_text("dep-at-root", "1.0.0")),
                // The base holds no lockfile at that root, and every version then counts as new.
                "package/mike/one" => LockBaseRead::Absent,
                // The base holds this version, so nothing is new here.
                "package/bravo/one" => LockBaseRead::Text(lockfile_text("dep-bravo", "1.0.1")),
                other => {
                    panic!("the comparison read the crate root {other}, which the mixture does not hold")
                }
            };
        },
        &settings(),
        &registry,
        0,
    )
    .expect("every read of the base answered");

    assert_every_root_read_once(&read_roots, &snapshots);

    // The crates whose locked version no base lockfile holds:
    // the one whose base holds an older version, the one at the catalog root,
    // and the one whose base holds no lockfile.
    let new_since_base: [&str; 3] = ["dep-at-root", "dep-mike", "dep-zulu"];
    let mut looked_up: Vec<String> = registry
        .asked
        .borrow()
        .iter()
        .filter_map(|entry| return entry.strip_prefix("history:").map(str::to_string))
        .collect();
    looked_up.sort();
    assert_eq!(
        looked_up, new_since_base,
        "the registry was asked about the crates {looked_up:?}, where the versions new since the base belong to {new_since_base:?}"
    );

    assert_eq!(
        outcome.problems.len(),
        new_since_base.len(),
        "the check found {:?}, where one version per crate is new since the base",
        outcome.problems
    );
    for crate_name in new_since_base {
        assert!(
            outcome.problems.iter().any(|problem| {
                return problem.contains(&format!("{crate_name}@1.0.1 has trust level 1"));
            }),
            "no finding names {crate_name}@1.0.1, which is new since the base: {:?}",
            outcome.problems
        );
    }
}

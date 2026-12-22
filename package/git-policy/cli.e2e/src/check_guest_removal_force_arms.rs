//! What:
//!  The removal-force guest arms catalog and the selection,
//!  nextest filterset and marker helpers built from it.
//! Why:
//!  The Rust driver must name the same arms,
//!  print the same markers and refuse unknown arm words with the captured
//!  TypeScript sentences before any legacy TypeScript is removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { REMOVAL_FORCE_ARMS, filtersetOf, markersOf, selectedArms } from './removal-force-guest-arms.ts';
//! ```

/// Import the shared refusal record.
/// What:
///     `GuestScriptRefusal` carries the TypeScript error class name and
///     sentence (siblings `GuestDriverError` and plain `Error` are represented by its kind).
/// Why:
///     `selectedArms` throws a plain `Error` in TypeScript,
/// so the typed
///     refusal keeps both the class name and exact message for callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`unknown arm(s) ${unknown.join(', ')}; use ${known}`);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// What:
///  One removal-force arm as the command line names it,
///  the nextest test substring it selects and the marker lines it prints.
///  The text fields are `&'static str` slices because every arm lives in the
///  static catalog below (siblings `String` would allocate for each read).
/// Why:
///  The driver builds the nextest filterset and required markers from this one
///  table,
///  so a renamed arm moves in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RemovalForceArm = { readonly only: string; readonly test: string; readonly markers: readonly string[] };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RemovalForceArm {
    /// What:
    ///  The word `--arms` takes for this arm,
    ///  such as `4a`;
    ///  `&'static str` borrows the static catalog entry
    ///  instead of allocating a `String`.
    /// Why:
    ///  `selectedArms` compares this spelling against the comma-separated word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly only: string;
    /// ```
    pub only: &'static str,
    /// What:
    ///  The substring of the test name that nextest's `test(...)`
    ///  predicate matches;
    ///  `&'static str` borrows the catalog text.
    /// Why:
    ///  `filtersetOf` wraps each selected test in `test(...)`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly test: string;
    /// ```
    pub test: &'static str,
    /// What:
    ///  The lines the arm prints when it performed its scene,
    ///  as a borrowed static slice of static text.
    /// Why:
    ///  The driver requires every one of these lines in the pulled arm log.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly markers: readonly string[];
    /// ```
    pub markers: &'static [&'static str],
}

/// What:
///  Every arm the removal-force driver can run,
///  in the order the arm brief and command line use.
///  A static slice is the simplest ordered record (siblings `Vec` would
///  allocate at run time and change no answer).
/// Why:
///  Selection order,
///  filterset order and marker order all come from this one
///  catalog,
///  matching `removal-force-guest-arms.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const REMOVAL_FORCE_ARMS: readonly RemovalForceArm[] = [ ... ];
/// ```
pub const REMOVAL_FORCE_ARMS: &[RemovalForceArm] = &[
    RemovalForceArm {
        only: "1",
        test: "the_staging_folder_arm",
        markers: &[
            "REMOVAL-FORCE arm=1 one-force=unmounted-there-then-destroyed receipt=done staging=gone",
        ],
    },
    RemovalForceArm {
        only: "2",
        test: "the_snapshot_batch_arm",
        markers: &["REMOVAL-FORCE arm=2 live-proof=pool-list"],
    },
    RemovalForceArm {
        only: "3",
        test: "a_clone_the_wrapper_cannot_prove_arm",
        markers: &[
            "REMOVAL-FORCE arm=3 refused=none-and-one destroyed=two",
            "REMOVAL-FORCE arm=3 origin-of-the-live-clone=destroyed record-origin=standing",
        ],
    },
    RemovalForceArm {
        only: "3b",
        test: "a_reused_names_origin_another_clone_depends_on_arm",
        markers: &[
            "REMOVAL-FORCE arm=12 origin-of-the-live-clone=standing another-clone-holds-it=yes report-names-it=yes",
        ],
    },
    RemovalForceArm {
        only: "4a",
        test: "with_no_force_arm",
        markers: &["REMOVAL-FORCE arm=4a no-force=refused settling=refused plan=kept"],
    },
    RemovalForceArm {
        only: "4b",
        test: "with_one_force_arm",
        markers: &["REMOVAL-FORCE arm=4b one-force=destroyed"],
    },
    RemovalForceArm {
        only: "4c",
        test: "with_two_forces_arm",
        markers: &["REMOVAL-FORCE arm=4c two-forces=destroyed"],
    },
    RemovalForceArm {
        only: "4d",
        test: "the_clone_gone_arm",
        markers: &["REMOVAL-FORCE arm=4d left-with=no-route plan=kept clone=gone settling=refused"],
    },
    RemovalForceArm {
        only: "5",
        test: "a_persons_lock_arm",
        markers: &["REMOVAL-FORCE arm=5 two-forces=lock-deleted-and-worktree-removed"],
    },
    RemovalForceArm {
        only: "6a",
        test: "a_modified_file_arm",
        markers: &["REMOVAL-FORCE arm=6a modified=refused-without-force removed-with-one"],
    },
    RemovalForceArm {
        only: "6b",
        test: "an_untracked_file_arm",
        markers: &["REMOVAL-FORCE arm=6b untracked=refused-without-force removed-with-one"],
    },
    RemovalForceArm {
        only: "6c",
        test: "a_staged_change_arm",
        markers: &[
            "REMOVAL-FORCE arm=6c staged=refused-without-force-as-git-does removed-with-one",
        ],
    },
    RemovalForceArm {
        only: "7a",
        test: "a_working_directorys_arm",
        markers: &["REMOVAL-FORCE arm=13 holder-shape=working-directory"],
    },
    RemovalForceArm {
        only: "7b",
        test: "an_open_files_arm",
        markers: &["REMOVAL-FORCE arm=14 holder-shape=open-file"],
    },
    RemovalForceArm {
        only: "7c",
        test: "a_holders_namespaces_arm",
        markers: &["REMOVAL-FORCE arm=15 holder-shape=own-mount-namespace"],
    },
    RemovalForceArm {
        only: "7d",
        test: "a_shell_standing_in_the_clones_arm",
        markers: &["REMOVAL-FORCE arm=16 holder-shape=shell-in-the-clone"],
    },
    RemovalForceArm {
        only: "7e",
        test: "a_holder_the_command_may_end_arm",
        markers: &["REMOVAL-FORCE arm=17 holder-shape=unit-of-its-own"],
    },
    RemovalForceArm {
        only: "7f",
        test: "a_slot_nothing_holds_arm",
        markers: &["REMOVAL-FORCE arm=18 holder-shape=nothing-holds-it"],
    },
];

/// What:
///  One nextest predicate per selected arm,
///  joined by ` | ` so nextest selects any of them.
///  The result is an owned `String` because it is written into a script
///  (sibling `&str` cannot own the joined text).
/// Why:
///  The arm script passes this filterset verbatim to `cargo nextest run`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filtersetOf({ arms }: { arms: readonly RemovalForceArm[] }): string {
///   return arms.map((arm) => `test(${arm.test})`).join(' | ');
/// }
/// ```
pub fn filterset_of(arms: &[&RemovalForceArm]) -> String {
    // What: Collect each predicate in the caller's arm order.
    // Why: nextest reads the predicates as one disjunction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tests: string[] = [];
    // ```
    let mut tests: Vec<String> = Vec::new();
    for arm in arms {
        // What: Format one `test(...)` predicate for this arm.
        // Why: It matches the test name nextest prints.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // tests.push(`test(${selected.test})`);
        // ```
        tests.push(format!("test({})", arm.test));
    }
    // What: Join the predicates with the separator nextest reads as "or".
    // Why: One filterset script word selects the selected arms.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return tests.join(' | ');
    // ```
    return tests.join(" | ");
}

/// What:
///  Every marker line the selected arms promise,
///  in arm and marker order.
///  `Vec<String>` owns copies because the script builder consumes the list
///  (sibling `Vec<&str>` would borrow the static catalog and still need
///  string text for the shell quote).
/// Why:
///  The arm step requires each promised line in the pulled arm log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markersOf({ arms }): readonly string[] {
///   return arms.flatMap((arm) => arm.markers);
/// }
/// ```
pub fn markers_of(arms: &[&RemovalForceArm]) -> Vec<String> {
    // What: Collect every marker in arm order.
    // Why: Missing-marker refusals name them in the order the arms declared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const markers: string[] = [];
    // ```
    let mut markers: Vec<String> = Vec::new();
    for arm in arms {
        for marker in arm.markers {
            // What: Copy one marker text into the owned list.
            // Why: The script builder receives an owned list of markers.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // markers.push(marker);
            // ```
            markers.push((*marker).to_owned());
        }
    }
    return markers;
}

/// What:
///  The arms a comma-separated `--arms` word selects,
///  or the whole catalog for an empty word.
///  The returned references point into the static catalog (siblings
///  `Vec<RemovalForceArm>` would copy every record).
/// Why:
///  Duplicate names collapse and output follows the catalog order,
///  while any unknown name refuses with the exact TypeScript sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectedArms({ word }: { word: string }): readonly RemovalForceArm[] {
///   if (word === '') return REMOVAL_FORCE_ARMS;
///   const wanted = word.split(',');
///   const unknown = wanted.filter((only) => !REMOVAL_FORCE_ARMS.some((known) => known.only === only));
///   if (unknown.length > 0) throw new Error(`unknown arm(s) ${unknown.join(', ')}; use ${known}`);
///   return REMOVAL_FORCE_ARMS.filter((known) => wanted.includes(known.only));
/// }
/// ```
pub fn selected_arms(word: &str) -> Result<Vec<&'static RemovalForceArm>, GuestScriptRefusal> {
    // What: An empty word selects every arm in catalog order.
    // Why: The driver runs the whole catalog when `--arms` gives no word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (word === '') return REMOVAL_FORCE_ARMS;
    // ```
    if word.is_empty() {
        // What: Borrow every static arm into the result list.
        // Why: Callers expect one uniform selection shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [...REMOVAL_FORCE_ARMS];
        // ```
        let mut all_arms: Vec<&'static RemovalForceArm> = Vec::new();
        for arm in REMOVAL_FORCE_ARMS {
            all_arms.push(arm);
        }
        return Ok(all_arms);
    }
    // What: Split the word on commas exactly as `String.prototype.split` does.
    // Why: Empty segments stay words and are refused as unknown names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted: readonly string[] = word.split(',');
    // ```
    let wanted: Vec<&str> = word.split(',').collect();
    // What: Collect every wanted name that the catalog does not hold.
    // Why: One typo refuses the run instead of skipping an arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unknown: string[] = [];
    // ```
    let mut unknown: Vec<&str> = Vec::new();
    for candidate in &wanted {
        // What: Test whether any catalog arm carries this exact name.
        // Why: An arm name matches only its whole spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const known = REMOVAL_FORCE_ARMS.some((arm) => arm.only === candidate);
        // ```
        let mut known: bool = false;
        for arm in REMOVAL_FORCE_ARMS {
            if arm.only == *candidate {
                known = true;
            }
        }
        if !known {
            unknown.push(candidate);
        }
    }
    if !unknown.is_empty() {
        // What: Build the catalog's arm names for the refusal's "use" clause.
        // Why: A typo is answered with every valid arm word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const knownWords = REMOVAL_FORCE_ARMS.map((arm) => arm.only).join(', ');
        // ```
        let mut known_words: Vec<&str> = Vec::new();
        for arm in REMOVAL_FORCE_ARMS {
            known_words.push(arm.only);
        }
        let known_text: String = known_words.join(", ");
        // What: Format the plain-Error sentence with the unknown and known names.
        // Why: The captured TypeScript error text requires both lists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`unknown arm(s) ${unknown.join(', ')}; use ${known_text}`);
        // ```
        let message: String = format!("unknown arm(s) {}; use {known_text}", unknown.join(", "));
        return Err(GuestScriptRefusal::plain(message));
    }
    // What: Keep only catalog arms whose name the word asked for.
    // Why: The result is in catalog order with duplicates collapsed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return REMOVAL_FORCE_ARMS.filter((arm) => wanted.includes(arm.only));
    // ```
    let mut selected: Vec<&'static RemovalForceArm> = Vec::new();
    for arm in REMOVAL_FORCE_ARMS {
        let mut was_named: bool = false;
        for candidate in &wanted {
            if *candidate == arm.only {
                was_named = true;
            }
        }
        if was_named {
            selected.push(arm);
        }
    }
    return Ok(selected);
}

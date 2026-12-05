//! What:
//! The control that every limit this crate ships and the second pass of `0.2.7-alpha.31` named has a measurement,
//! an owner decision or a sentence saying plainly that it has neither,
//! in the documentation above its declaration.
//! Why:
//! The repository's rule is that a shipped resource limit cites a workload measurement or an owner decision beside the value (`AGENTS.md`,
//! rule `LQM`),
//! and L-9 of that read found six figures in this crate with nothing beside them.
//! A control on the words is the only kind that can hold that rule for a figure nobody measured:
//! no behaviour changes when a limit loses its sentence,
//! and no test of the behaviour can tell a cited figure from an uncited one.
//! What the control does not do:
//! it reads a list of the limits the read named,
//! written below,
//! and not every constant of the crate,
//! so a limit outside that list is held by review and not by this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const limit of limits) {
//!   const documentation = docBlockAbove(readFileSync(limit.file, 'utf8'), limit.name);
//!   expect(documentation).not.toBe('');
//!   expect(documentation).toMatch(/doc\/|Neither a measurement nor an owner decision|owner’s rule/);
//! }
//! ```

/// What:
/// One limit this crate ships,
/// with the file that declares it,
/// that file's text and the name the declaration holds.
/// Why:
/// The control has to say which file each figure lives in,
/// because a figure and the sentence beside it are in the same file and nowhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AShippedLimit = { name: string; file: string; source: string };
/// ```
struct AShippedLimit {
    /// What:
    /// The constant's name,
    /// exactly as its declaration spells it.
    /// Why:
    /// The documentation is found by the declaration,
    /// and a name that drifts would make the control read the wrong lines or none.
    name: &'static str,
    /// What:
    /// The file that declares it,
    /// relative to this crate's `src` folder.
    /// Why:
    /// A failure has to name the file a reader opens,
    /// and a limit is documented beside its own declaration.
    file: &'static str,
    /// What:
    /// That file's whole text,
    /// compiled into this test binary.
    /// Why:
    /// The control reads the shipped file itself and not a copy of its words.
    source: &'static str,
}

/// What:
/// The words that say plainly a figure has neither a measurement nor an owner decision beside it,
/// which the rule allows in place of a citation.
/// Why:
/// A figure nobody could measure here keeps its value and says so,
/// and the control has to recognise the sentence it kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTHING_BESIDE_IT = 'Neither a measurement nor an owner decision';
/// ```
const NOTHING_BESIDE_IT: &str = "Neither a measurement nor an owner decision";

/// What:
/// The words that name the owner's rule a delegated pick rests on.
/// Why:
/// A delegated pick under the owner's rule that nothing waits without end is an owner decision named beside the value,
/// which is what the rule asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_OWNERS_RULE = "owner's rule";
/// ```
const THE_OWNERS_RULE: &str = "owner's rule";

/// What:
/// The marker of a citation to a record this repository holds.
/// Why:
/// A figure that cites a measurement names the file the measurement is in,
/// and both of this crate's record folders sit under `doc/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_RECORD_THIS_REPOSITORY_HOLDS = 'doc/';
/// ```
const A_RECORD_THIS_REPOSITORY_HOLDS: &str = "doc/";

/// What:
/// The documentation above the declaration of `name` in `source`:
/// every `///` line immediately above the line that declares the constant,
/// joined into one text.
/// Why:
/// A doc block is where a limit's sentence lives,
/// and the control has to read that block and no comment elsewhere in the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theDocumentationAbove(source: string, name: string): string {
///   const lines = source.split('\n');
///   const declaredAt = lines.findLastIndex((line) => line.includes(`const ${name}:`) && !line.trimStart().startsWith('///'));
///   if (declaredAt < 0) throw new Error(`no declaration of ${name}`);
///   let first = declaredAt;
///   while (first > 0 && lines[first - 1].trimStart().startsWith('///')) first -= 1;
///   return lines.slice(first, declaredAt).join('\n');
/// }
/// ```
fn the_documentation_above(
    source: &str,
    name: &str,
) -> String {
    // What:
    // the declaration the block belongs to,
    // spelled as the source spells it.
    // Why:
    // The search below is for one line,
    // and the line has to be the constant's own and not a mention of it in prose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const declaration = `const ${name}:`;
    // ```
    let declaration: String = format!("const {name}:");
    // What:
    // every line of the file,
    // which is what the walk above the declaration needs.
    // Why:
    // The block is a run of lines ending at the declaration,
    // and a line is the unit both the search and the walk take.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = source.split('\n');
    // ```
    let lines: Vec<&str> = source.lines().collect();
    // What:
    // the line that declares the constant,
    // which is the last line holding `const <name>:` that is not itself documentation.
    // Why:
    // A doc block may quote the declaration in its pseudocode,
    // and that quoted line starts with `///`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const declaredAt = lines.findLastIndex((line) => line.includes(declaration) && !line.trimStart().startsWith('///'));
    // ```
    let declared_at: usize = lines
        .iter()
        .rposition(|line| {
            return line.contains(&declaration) && !line.trim_start().starts_with("///");
        })
        .expect("this file declares the constant the control names");
    // What:
    // the first line of the doc block that ends at the declaration,
    // found by walking up over every line that is documentation.
    // Why:
    // The block's length is the file's business and not the control's,
    // so the walk stops at the first line that is not one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let first = declaredAt;
    // while (first > 0 && lines[first - 1].trimStart().startsWith('///')) first -= 1;
    // ```
    let mut first: usize = declared_at;
    while first > 0 && lines[first - 1].trim_start().starts_with("///") {
        first -= 1;
    }
    return lines[first..declared_at].join("\n");
}

/// What:
/// The limits the second pass of `0.2.7-alpha.31` named under L-9,
/// and the bounds this crate had already cited beside their values,
/// each with the file its declaration is in.
/// Why:
/// The control's claim is about a list a person can check,
/// so the list is written once and each entry names its file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIMITS: AShippedLimit[] = [ { name: 'START_RETRY_BUDGET', file: 'start_retry.rs', source: START_RETRY }, ... ];
/// ```
fn the_limits() -> Vec<AShippedLimit> {
    return vec![
        AShippedLimit {
            name: "START_RETRY_BUDGET",
            file: "start_retry.rs",
            source: include_str!("start_retry.rs"),
        },
        AShippedLimit {
            name: "FIRST_PAUSE",
            file: "start_retry.rs",
            source: include_str!("start_retry.rs"),
        },
        AShippedLimit {
            name: "LONGEST_PAUSE",
            file: "start_retry.rs",
            source: include_str!("start_retry.rs"),
        },
        AShippedLimit {
            name: "BUSY_FILE_RETRY_BUDGET",
            file: "start_retry.rs",
            source: include_str!("start_retry.rs"),
        },
        AShippedLimit {
            name: "MAX_NESTING",
            file: "nesting.rs",
            source: include_str!("nesting.rs"),
        },
        AShippedLimit {
            name: "CHECK_DEADLINE",
            file: "toolchain/repository_link_cause.rs",
            source: include_str!("toolchain/repository_link_cause.rs"),
        },
        AShippedLimit {
            name: "CHECK_POLL",
            file: "toolchain/repository_link_cause.rs",
            source: include_str!("toolchain/repository_link_cause.rs"),
        },
        AShippedLimit {
            name: "THE_BOUND_ON_ENDING_THE_CHECK",
            file: "toolchain/repository_link_cause.rs",
            source: include_str!("toolchain/repository_link_cause.rs"),
        },
        AShippedLimit {
            name: "MAX_REDIRECTS",
            file: "toolchain/http.rs",
            source: include_str!("toolchain/http.rs"),
        },
        AShippedLimit {
            name: "CONNECT_AND_HEADERS_TIMEOUT_SECONDS",
            file: "toolchain/http.rs",
            source: include_str!("toolchain/http.rs"),
        },
        AShippedLimit {
            name: "GET_TIMEOUT_SECONDS",
            file: "toolchain/http.rs",
            source: include_str!("toolchain/http.rs"),
        },
        AShippedLimit {
            name: "DOWNLOAD_IDLE_TIMEOUT_SECONDS",
            file: "toolchain/http.rs",
            source: include_str!("toolchain/http.rs"),
        },
        AShippedLimit {
            name: "DOWNLOAD_TOTAL_TIMEOUT_SECONDS",
            file: "toolchain/http.rs",
            source: include_str!("toolchain/http.rs"),
        },
        AShippedLimit {
            name: "MAX_LAUNCHER_CHAIN",
            file: "toolchain/launcher_chain.rs",
            source: include_str!("toolchain/launcher_chain.rs"),
        },
        AShippedLimit {
            name: "MAX_LAUNCHER_HOPS",
            file: "shadow_identity/launcher_chain.rs",
            source: include_str!("shadow_identity/launcher_chain.rs"),
        },
        AShippedLimit {
            name: "A_WAIT_LONGER_THAN_ORDINARY",
            file: "toolchain/runner/the_bounds_on_a_wait.rs",
            source: include_str!("toolchain/runner/the_bounds_on_a_wait.rs"),
        },
        AShippedLimit {
            name: "THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS",
            file: "toolchain/runner/the_bounds_on_a_wait.rs",
            source: include_str!("toolchain/runner/the_bounds_on_a_wait.rs"),
        },
        AShippedLimit {
            name: "THE_BOUND_ON_ENDING_A_PROGRAM",
            file: "toolchain/runner/the_bounds_on_a_wait.rs",
            source: include_str!("toolchain/runner/the_bounds_on_a_wait.rs"),
        },
        AShippedLimit {
            name: "THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES",
            file: "toolchain/runner/the_bounds_on_a_wait.rs",
            source: include_str!("toolchain/runner/the_bounds_on_a_wait.rs"),
        },
        // What: the bound the command that enables the cleanup pass's path unit gives each ask of the manager.
        // Why: the round that built that command added a wait for a program, and a wait this crate ships holds a
        //  sentence beside its value like every other one here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // { name: 'THE_BOUND_ON_ASKING_THE_MANAGER', file: 'toolchain/commands/the_service_install_verb.rs', source: THE_SERVICE_INSTALL_VERB }
        // ```
        AShippedLimit {
            name: "THE_BOUND_ON_ASKING_THE_MANAGER",
            file: "toolchain/commands/the_service_install_verb.rs",
            source: include_str!("toolchain/commands/the_service_install_verb.rs"),
        },
    ];
}

/// What:
/// Every limit in the list above states,
/// in the documentation above its declaration,
/// either a record this repository holds,
/// the owner's rule it was chosen under,
/// or that neither a measurement nor an owner decision stands beside it.
/// Why:
/// This is the repository's rule for a shipped limit,
/// and the release that the second pass read had six figures in this crate with nothing beside them (L-9).
/// A figure with no measurement is not mended by inventing one:
/// the sentence that says so is the mend,
/// and this control holds it.
#[test]
fn every_limit_the_second_pass_named_states_a_measurement_a_decision_or_that_it_has_neither() {
    for limit in the_limits() {
        // What:
        // the documentation directly above this limit's declaration,
        // which is where its sentence lives.
        // Why:
        // A figure is judged beside its value and not in a document elsewhere,
        // so the block is what the control has to read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const documentation = theDocumentationAbove(limit.source, limit.name);
        // ```
        let documentation: String = the_documentation_above(limit.source, limit.name);
        assert!(
            !documentation.is_empty(),
            "{} declares {} with no documentation above it",
            limit.file,
            limit.name
        );
        // What:
        // whether that block names a record, the owner's rule, or the sentence that says nothing stands beside it.
        // Why:
        // The three are the rule's whole currency:
        // a measurement (which lives in a record), an owner's decision, or an honest "neither".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const states = documentation.includes('doc/') || documentation.includes("owner's rule") || documentation.includes(NOTHING_BESIDE_IT);
        // ```
        let states_one_of_the_three: bool = documentation.contains(A_RECORD_THIS_REPOSITORY_HOLDS)
            || documentation.contains(THE_OWNERS_RULE)
            || documentation.contains(NOTHING_BESIDE_IT);
        assert!(
            states_one_of_the_three,
            "{}: {} states no record, no owner's rule and no sentence that neither stands beside it: {}",
            limit.file, limit.name, documentation
        );
    }
}

/// What:
/// The record each figure this crate ships cites beside its value:
/// a pair of the constant's name,
/// and the one record its documentation above the declaration must name.
/// Why:
/// The control above accepts the record marker `doc/` anywhere in a block,
/// which a block that names a record for another reason also satisfies;
/// each pair here says which record a figure that has one must name,
/// so a figure that loses its citation fails the build,
/// and not only the sentence beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CITED: Array<[string, string]> = [['MAX_NESTING', 'doc/the-depth-...-2026-12-01.md']];
/// ```
fn cited_records() -> Vec<(&'static str, &'static str)> {
    // What: one pair, the nesting limit and the measurement that now stands beside it.
    // Why: until the round of 2026-12-01 this figure cited the shape of a chain and had no measurement;
    //  that round measured how deep an honest chain of `mpm` starts reads, and the page holds it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [['MAX_NESTING', 'doc/the-depth-a-chain-of-mpm-starts-reads-and-the-measurement-beside-the-nesting-limit-2026-12-01.md']];
    // ```
    return vec![(
        "MAX_NESTING",
        "doc/the-depth-a-chain-of-mpm-starts-reads-and-the-measurement-beside-the-nesting-limit-2026-12-01.md",
    )];
}

/// What:
/// Every figure named in the list above names that record in its own documentation:
/// the text directly above its declaration.
/// Why:
/// This is the rule's own reading of a citation,
/// and it holds the tie between one figure and the one measurement that stands beside it.
#[test]
fn every_limit_this_round_gave_a_record_cites_it_in_its_own_documentation() {
    for (name, record) in cited_records() {
        // What: the entry of the crate's own list that the pair names.
        // Why: that entry holds the file to open and the text to search.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const limit = theLimits().find((entry) => entry.name === name)!;
        // ```
        let limit: AShippedLimit = the_limits()
            .into_iter()
            .find(|limit| return limit.name == name)
            .expect("the list above holds every limit a citation names");
        // What: the documentation directly above this limit's declaration.
        // Why: a citation is judged where its figure is.
        let documentation: String = the_documentation_above(limit.source, limit.name);
        // What: whether that block names the record the pair gives.
        // Why: a block that names a different record for another reason is no citation of this one.
        assert!(
            documentation.contains(record),
            "{}: {} names no record of its own above the declaration, expected {record}: {documentation}",
            limit.file,
            limit.name
        );
    }
}

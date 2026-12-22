//! What:
//!  Round four of the crate split's call-shape reading.
//! Why:
//!  Round four counts five shapes step four's call changes left in the crate's
//!  code and names every missing one;
//!  comments and literals are blanked before the line scans read them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-call-and-byte-readings.ts
//! // roundFour({ sources })
//! ```

/// Import the shared source record and round reading.
use crate::split_placement_inputs::{
    CrateSources,
    ReadReading,
    RoundReading,
};
/// Import the code-line declaration reader.
use crate::split_syntax_in_code_declarations::declaration_of;
/// Import the shared line splitter.
use crate::split_syntax_in_code_lines::lines_of;
/// Import the declaration,
/// field and parameter scans and the code blanker.
use crate::split_syntax_in_code_scans::{
    declares_a_type,
    text_outside_its_comments_and_literals,
    writes_field,
    writes_parameter,
};

/// What:
///  The type the after-stop action is handed as,
///  which the tree declares as the trait its caller builds.
/// Why:
///  The fifth shape is read by either the trait declaration or the parameter
///  spelling the plan leaves open.
const AFTER_THE_STOP_TYPE: &str = "AfterTheStop";
/// What:
///  The parameter or field name the after-stop action is handed by.
/// Why:
///  Either spelling alone satisfies the fifth call shape.
const AFTER_THE_STOP_PARAMETER: &str = "after_the_stop";
/// What:
///  The sentence every round four line ends with,
///  naming the spellings accepted and the part left unread.
/// Why:
///  The command prints this sentence unchanged on every run.
const UNREAD_ROUND_FOUR: &str = "it reads the after-stop action as either the trait or the parameter, and does not read that the watcher's signature lost its lock ledger or that its caller sweeps after the stop";

/// What:
///  One call shape round four counts,
///  with its printed name and the line predicate that declares it.
/// Why:
///  The five shapes are checked in one fixed order so every absent list reads
///  the same way as the TypeScript output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CallShape = { readonly name: string; readonly declaredBy: (line: string) => boolean };
/// ```
struct CallShape {
    /// What the missing line calls the shape.
    name: &'static str,
    /// Whether one code line declares the shape.
    declared_by: fn(&str) -> bool,
}

/// What:
///  Whether one line declares the `Finished` type.
/// Why:
///  The first call shape is a struct or enum declaration of that name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// declaresAType({ line, names: ['Finished'] })
/// ```
fn finished_declared_by(line: &str) -> bool {
    return declares_a_type(line, &["Finished"]);
}

/// What:
///  Whether one line declares the `NextCommand` type.
/// Why:
///  The second call shape is a struct or enum declaration of that name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// declaresAType({ line, names: ['NextCommand'] })
/// ```
fn next_command_declared_by(line: &str) -> bool {
    return declares_a_type(line, &["NextCommand"]);
}

/// What:
///  Whether one line writes the settings and attributes parameter.
/// Why:
///  The third call shape is the `system_attributes` parameter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writesParameter({ line, name: 'system_attributes' })
/// ```
fn settings_paths_declared_by(line: &str) -> bool {
    return writes_parameter(line, "system_attributes");
}

/// What:
///  Whether one line writes the step record field on the Git context.
/// Why:
///  The fourth call shape is the `step_record: CurrentStepRecord` field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writesField({ line, field: 'step_record', type: 'CurrentStepRecord' })
/// ```
fn step_record_declared_by(line: &str) -> bool {
    return writes_field(line, "step_record", "CurrentStepRecord");
}

/// What:
///  Whether one line declares the after-stop action by either spelling.
/// Why:
///  The fifth shape is the trait declaration or the parameter spelling,
///  as the plan names neither one alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// declarationOf({ code: line, name: AFTER_THE_STOP_TYPE }).declaration !== undefined
///   || writesParameter({ line, name: AFTER_THE_STOP_PARAMETER })
/// ```
fn after_stop_declared_by(line: &str) -> bool {
    // What: `found` is the declaration of the action's own type on this line, when present.
    // Why:  A trait declaration satisfies the fifth shape before the parameter check runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = declarationOf({ code: line, name: AFTER_THE_STOP_TYPE });
    // ```
    let found = declaration_of(line, AFTER_THE_STOP_TYPE);
    return found.is_some() || writes_parameter(line, AFTER_THE_STOP_PARAMETER);
}

/// What:
///  The five call shapes round four counts.
/// Why:
///  Their order is the printed absent-list order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CALL_SHAPES: readonly CallShape[] = [ ... ];
/// ```
const CALL_SHAPES: [CallShape; 5] = [
    CallShape {
        name: "Finished",
        declared_by: finished_declared_by,
    },
    CallShape {
        name: "NextCommand",
        declared_by: next_command_declared_by,
    },
    CallShape {
        name: "the settings and attributes paths",
        declared_by: settings_paths_declared_by,
    },
    CallShape {
        name: "the step record on the Git context",
        declared_by: step_record_declared_by,
    },
    CallShape {
        name: "the after-stop action the caller builds",
        declared_by: after_stop_declared_by,
    },
];

/// What:
///  Whether any source text declares one call shape outside its comments and literals.
/// Why:
///  Every file is read with its non-code pieces blanked and split into lines,
///  and the first declaring line stops the search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shapeDeclared(sources: CrateSources, shape: CallShape): boolean
/// ```
fn shape_is_declared(
    sources: &CrateSources,
    shape: &CallShape,
) -> bool {
    for text in sources.texts.values() {
        // What: `outside` is the source text with comments and literals blanked.
        // Why:  A shape named only in a comment or string does not count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outside = textOutsideItsCommentsAndLiterals({ text });
        // ```
        let outside: String = text_outside_its_comments_and_literals(text.as_str());
        for line in lines_of(outside.as_str()) {
            // What: `declares` is the shape's line predicate.
            // Why:  Calling it for each line keeps the declaration checks in one table.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (shape.declaredBy(line)) return true;
            // ```
            let declares: fn(&str) -> bool = shape.declared_by;
            if declares(line.as_str()) {
                return true;
            }
        }
    }
    return false;
}

/// What:
///  Round four:
///  the five call shapes step four's call changes left.
/// Why:
///  The round reads done when every named shape is declared in the crate's
///  code;
///  otherwise its reason names each absent shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function roundFour({ sources }: { sources: CrateSources }): RoundReading
/// ```
pub fn round_four(sources: &CrateSources) -> RoundReading {
    // The names of the shapes no source file declares.
    let mut absent: Vec<String> = Vec::new();
    for shape in &CALL_SHAPES {
        if !shape_is_declared(sources, shape) {
            absent.push(shape.name.to_owned());
        }
    }
    // What: `reason` names either all declared shapes or every absent shape.
    // Why:  The sentence every run ends with is appended unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reason = absent.length === 0
    //   ? `${CALL_SHAPES.length} call shapes are declared; ${unread}`
    //   : `${absent.length} of ${CALL_SHAPES.length} call shapes are absent: ${absent.map((shape) => shape.name).join(', ')}; ${unread}`;
    // ```
    let reason: String = if absent.is_empty() {
        format!(
            "{} call shapes are declared; {UNREAD_ROUND_FOUR}",
            CALL_SHAPES.len()
        )
    } else {
        format!(
            "{} of {} call shapes are absent: {}; {UNREAD_ROUND_FOUR}",
            absent.len(),
            CALL_SHAPES.len(),
            absent.join(", ")
        )
    };
    return RoundReading {
        number: 4,
        round: "split-call-changes".to_owned(),
        done: absent.is_empty(),
        read: ReadReading {
            count: sources.sources.len(),
            noun: "source files".to_owned(),
        },
        reason,
        tool_failure: None,
    };
}

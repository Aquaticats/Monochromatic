//! What:
//!  The proof each added allow-list line owes and the sentence a refused line prints.
//! Why:
//!  Every fan-out beyond the first line must name the file pair that proves its use,
//!  and a line no branch can write stops the move with one exact sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { provedAllowLines, lineMayStand, anAllowListLineTheMoveCannotWrite } from './native-source-folder-move-the-proof-of-an-allow-list-line.ts';
//! ```

/// Import the wire records for lines and proofs.
use crate::source_move_allow_model::{
    AddedAllowLine,
    AllowLineAnswer,
    AllowLineProof,
};

/// Keep each fan-out line beyond the first only when a file pair proves it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function provedAllowLines({ lines, proofs }) { const [first] = lines; const proved = lines.slice(1).flatMap((line, position) => { const proof = proofs[position + 1]; if (proof === undefined || proof.usedBy.length === 0) return []; return [{ line, proof }]; }); return { lines: first === undefined ? [] : [first, ...proved.map((one) => one.line)], added: proved.map((one) => ({ line: one.line, usedBy: one.proof.usedBy, stoodBefore: one.proof.stoodBefore })) }; }
/// ```
pub fn proved_allow_lines(
    lines: &[String],
    proofs: &[AllowLineProof],
) -> AllowLineAnswer {
    let mut kept: Vec<String> = Vec::new();
    let mut added: Vec<AddedAllowLine> = Vec::new();
    if let Some(first) = lines.first() {
        kept.push(first.clone());
    } else {
        return AllowLineAnswer {
            lines: kept,
            added,
        };
    }
    for (position, line) in lines.iter().skip(1).enumerate() {
        let proof: &AllowLineProof = match proofs.get(position + 1) {
            Some(found) => found,
            None => continue,
        };
        if proof.used_by.is_empty() {
            continue;
        }
        kept.push(line.clone());
        added.push(AddedAllowLine {
            line: line.clone(),
            used_by: proof.used_by.clone(),
            stood_before: proof.stood_before.clone(),
        });
    }
    return AllowLineAnswer {
        lines: kept,
        added,
    };
}

/// Whether one written line may stand as the line the list held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineMayStand({ stood, next, proof }) { return next === stood || proof.usedBy.length > 0; }
/// ```
pub fn line_may_stand(
    stood: &str,
    next: &str,
    proof: &AllowLineProof,
) -> bool {
    return next == stood || !proof.used_by.is_empty();
}

/// The sentence a line the move cannot write stops with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anAllowListLineTheMoveCannotWrite({ line, word }) { return `'layout-allow-list/folder-rule.txt' holds the line '${line}', which names '${word}' in a shape this tool does not rewrite: no file pair of the tree proves the use the line records, so write the line by hand for the folder its use lands in, or move the folder the line names as a folder of its own`; }
/// ```
pub fn an_allow_list_line_the_move_cannot_write(
    line: &str,
    word: &str,
) -> String {
    return format!(
        "'layout-allow-list/folder-rule.txt' holds the line '{line}', which names '{word}' in a shape this tool does not rewrite: no file pair of the tree proves the use the line records, so write the line by hand for the folder its use lands in, or move the folder the line names as a folder of its own"
    );
}

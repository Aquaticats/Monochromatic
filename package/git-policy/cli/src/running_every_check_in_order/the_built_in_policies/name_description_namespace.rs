//! What:
//!  Reading the namespace of a name:
//!  the `feat/` of `feat/ccc-push`,
//!  or the `penpot:` of `penpot:skip`,
//!  the way the oxlint rule `no-low-information-symbol-description` reads it
//!  (`namespaceParts` of that rule's `tokenize.ts`).
//! Why:
//!  One check is about the tail alone:
//!  a namespace does not rescue a generic tail,
//!  and `feat/ccc-push` is refused for what follows the slash.
//!  The other checks ask whether the name is namespaced at all,
//!  because they do not apply to a namespaced name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! namespaceParts({ description: 'feat/ccc-push' });
//! // { isNamespaced: true, namespaceWords: ['feat'], tailWords: ['ccc', 'push'] }
//! ```

use crate::running_every_check_in_order::the_built_in_policies::name_description_thresholds::NAMESPACE_DELIMITERS;
use crate::running_every_check_in_order::the_built_in_policies::name_description_words::split_description_words;

/// What:
///  `pub(crate) struct NamespaceParts` is what one name's namespace reading answers:
///  whether it has a prefix,
///  the words of that prefix,
///  and the words that follow it.
///  A `struct` is a record with named fields;
///  `bool` is true or false,
///  `Vec<String>` is an owned,
///  growable list whose siblings are `&[String]` and `[String; N]`.
/// Why:
///  `Vec<String>` owns the words so the caller keeps them after the borrowed name is gone,
///  and three callers read these fields,
///  so one record carries them rather than three separate questions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamespaceParts = { isNamespaced: boolean; namespaceWords: string[]; tailWords: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct NamespaceParts {
    /// Whether a space-free prefix stood before a delimiter.
    pub(crate) is_namespaced: bool,
    /// Words of the prefix;
    /// empty when the name has none.
    pub(crate) namespace_words: Vec<String>,
    /// Words after the delimiter,
    /// or every word when there is none.
    pub(crate) tail_words: Vec<String>,
}

/// What:
///  `pub(crate) fn namespace_parts({ description }) -> NamespaceParts` reads a name's namespace.
///  `&str` borrows the name.
/// Why:
///  The verdict needs both the tail's word count and whether the name is namespaced at all.
/// Gotcha:
///  A delimiter makes a namespace only when the text before it holds no space:
///  `File absent: eaten by cat` is prose,
///  not a namespace,
///  and the rule's own reading of this point decides it the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namespaceParts({ description }): NamespaceParts;
/// ```
pub(crate) fn namespace_parts(description: &str) -> NamespaceParts {
    // What: `for delimiter in NAMESPACE_DELIMITERS` borrows each delimiter in the order the rule tries them.
    // Why:  The slash is tried before the colon, so a name holding both is read from the slash.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const delimiter of NAMESPACE_DELIMITERS) { /* ... */ }
    // ```
    for delimiter in NAMESPACE_DELIMITERS {
        // What: `.find(delimiter)` answers the position of the first copy of that text in the name, or nothing.
        //       `&str` is the needle the delimiter already is.
        // Why:  A name with no delimiter of this kind has no prefix of this kind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = description.indexOf(delimiter);
        // if (index === -1) continue;
        // ```
        let Some(index) = description.find(delimiter) else {
            continue;
        };
        // What: `&description[..index]` borrows the text before the delimiter; `[..index]` is a byte range, and a
        //       delimiter is ASCII, so no character is cut in half.
        // Why:  The prefix is what a space in it would make prose.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const prefix = description.slice(0, index);
        // ```
        let prefix: &str = &description[..index];
        if prefix.is_empty() {
            continue;
        }
        if prefix.contains(' ') {
            continue;
        }
        return NamespaceParts {
            is_namespaced: true,
            namespace_words: split_description_words(prefix),
            // What: `&description[index + delimiter.len()..]` borrows everything after the delimiter.
            // Why:  The tail is the part the short-tail check counts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // tailWords: splitDescriptionWords({ description: description.slice(index + delimiter.length) }),
            // ```
            tail_words: split_description_words(&description[index + delimiter.len()..]),
        };
    }
    return NamespaceParts {
        is_namespaced: false,
        // What: `Vec::<String>::new()` is an empty list: a name with no prefix has no prefix words.
        // Why:  The field is written on every path, so the caller never reads an absent list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // namespaceWords: [],
        // ```
        namespace_words: Vec::<String>::new(),
        tail_words: split_description_words(description),
    };
}

/// The namespace reading of a name.
#[cfg(test)]
#[path = "name_description_namespace_tests.rs"]
mod tests;

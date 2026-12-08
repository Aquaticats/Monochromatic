//! What:
//!  Controls of the namespace reading:
//!  which names have a prefix,
//!  where it ends,
//!  and when a delimiter is prose.
//! Why:
//!  One check counts the words after the prefix and another asks only whether there is one,
//!  so a delimiter read as a namespace that is not one would refuse a name the rule passes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(namespaceParts('feat/ccc-push').tailWords).toEqual(['ccc', 'push']);
//! ```

/// The reading this control covers.
use super::namespace_parts;

/// A slash or a colon with a space-free prefix before it makes a namespace,
/// and the tail is what follows.
#[test]
fn a_namespace_is_a_space_free_prefix_before_a_delimiter() {
    let feature = namespace_parts("feat/ccc-push");
    assert!(feature.is_namespaced);
    assert_eq!(feature.namespace_words, vec!["feat"]);
    assert_eq!(feature.tail_words, vec!["ccc", "push"]);

    let prose = namespace_parts("File absent: eaten by cat");
    assert!(!prose.is_namespaced);
    assert!(prose.namespace_words.is_empty());
    assert_eq!(
        prose.tail_words,
        vec!["File", "absent", "eaten", "by", "cat"]
    );

    let plain = namespace_parts("translation-repair");
    assert!(!plain.is_namespaced);
    assert_eq!(plain.tail_words, vec!["translation", "repair"]);

    // A name that begins with the delimiter has no prefix before it, so it has no namespace.
    let leading = namespace_parts("/ccc-push");
    assert!(!leading.is_namespaced);

    // The slash is read before the colon, so a name holding both takes its tail from the slash.
    let both = namespace_parts("feat/ccc-push:retry");
    assert!(both.is_namespaced);
    assert_eq!(both.namespace_words, vec!["feat"]);
    // The colon is a separator to the splitter, so the tail is three words.
    assert_eq!(both.tail_words, vec!["ccc", "push", "retry"]);
}

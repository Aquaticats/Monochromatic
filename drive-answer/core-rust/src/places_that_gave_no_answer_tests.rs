//! Tests of which paths a silent place covers,
//! and of what a walk keeps.

/// Imports the functions under test.
use super::*;

#[test]
fn a_silent_place_covers_itself_and_what_lies_below_and_nothing_beside_it() {
    let unanswered = [PathBuf::from("/pretend/a"), PathBuf::from("/pretend/b/1")];
    let silent = SilentPlaces::among(&unanswered);
    let set: HashSet<PathBuf> = unanswered.iter().cloned().collect();
    for covered in ["/pretend/a", "/pretend/a/x/1", "/pretend/b/1"] {
        assert!(silent.cover(Path::new(covered)), "{covered}");
        assert!(lies_at_or_below(Path::new(covered), &set), "{covered}");
    }
    for known in ["/pretend", "/pretend/ab/1", "/pretend/b/2", "/pretend/b"] {
        assert!(!silent.cover(Path::new(known)), "{known}");
        assert!(!lies_at_or_below(Path::new(known), &set), "{known}");
    }
    assert!(!SilentPlaces::among(&[]).cover(Path::new("/pretend/a")));
}

#[test]
fn a_walk_keeps_what_it_could_not_ask_about_once_and_sorts_the_result() {
    let root = Path::new("/pretend");
    let listed = vec![
        root.join("a/1"),
        root.join("a/2"),
        root.join("b/3"),
        root.join("c"),
    ];
    // `a/2` was found although its folder is named as silent, so it is not added twice.
    let mut found = vec![root.join("c"), root.join("a/2")];
    keep_what_gave_no_answer(
        root,
        &listed,
        &mut found,
        &[root.join("a")],
        |sorted_in, paths| {
            assert_eq!(sorted_in, root);
            paths.sort();
        },
    );
    assert_eq!(
        found,
        vec![root.join("a/1"), root.join("a/2"), root.join("c")]
    );
}

#[test]
fn a_walk_that_was_answered_everywhere_is_taken_as_it_is() {
    let root = Path::new("/pretend");
    let mut found = vec![root.join("c"), root.join("a")];
    keep_what_gave_no_answer(root, &[root.join("b")], &mut found, &[], |_, _| {
        panic!("nothing to sort")
    });
    assert_eq!(found, vec![root.join("c"), root.join("a")]);
}

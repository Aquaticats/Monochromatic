//! What:
//!     The controls of `checking_names_in_settings.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('checkNames', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './checking_names_in_settings.ts';
/// ```
use super::*;

/// Names that all stand in one line.
fn mentions(
    names: &[&str],
    line: usize,
) -> Vec<Mention> {
    return names
        .iter()
        .map(|name| return (name.to_string(), line))
        .collect();
}

/// Merged graphs,
/// each in the line of its position.
fn merged(all: &[(&str, &[&str])]) -> Vec<Merged> {
    let mut graphs: Vec<Merged> = Vec::new();
    for (position, (name, parts)) in all.iter().enumerate() {
        graphs.push((
            (name.to_string(), position + 1),
            mentions(parts, position + 1),
        ));
    }
    return graphs;
}

/// The answer for merged graphs alone.
fn answer(all: &[(&str, &[&str])]) -> Result<(), String> {
    return check_names(&[], &merged(all));
}

#[test]
fn merged_graphs_can_be_inside_of_each_other() {
    assert_eq!(
        answer(&[
            ("merged/1", &["merged/2", "a"]),
            ("merged/2", &["b", "merged/3"]),
            ("merged/3", &["c", "d"]),
        ]),
        Ok(())
    );
}

#[test]
fn a_graph_is_only_in_one_place() {
    assert_eq!(
        answer(&[("merged/1", &["a", "b"]), ("merged/2", &["c", "a"])]),
        Err("Line 2: \"a\" is in two merged graphs.".to_string())
    );
}

#[test]
fn no_graph_is_inside_of_itself() {
    for (all, line) in [
        (vec![("merged/1", &["merged/1"] as &[&str])], 1),
        (
            vec![
                ("merged/3", &["a", "b"] as &[&str]),
                ("merged/1", &["merged/2"]),
                ("merged/2", &["merged/1"]),
            ],
            2,
        ),
    ] {
        assert_eq!(
            answer(&all),
            Err(format!("Line {line}: \"merged/1\" is made of itself."))
        );
    }
}

#[test]
fn a_merged_graph_that_is_named_is_described() {
    assert_eq!(
        answer(&[("merged/1", &["a", "merged/7"])]),
        Err("Line 1: There is no \"merged/7\" in \"graphs\".".to_string())
    );
    assert_eq!(
        check_names(
            &mentions(&["a", "merged/2"], 5),
            &merged(&[("merged/1", &["a"])])
        ),
        Err("Line 5: There is no \"merged/2\" in \"graphs\".".to_string())
    );
    // Any other name can be that of a disk that is not plugged in.
    assert_eq!(check_names(&mentions(&["gone"], 5), &[]), Ok(()));
}

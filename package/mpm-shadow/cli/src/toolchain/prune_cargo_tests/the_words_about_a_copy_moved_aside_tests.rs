//! What:
//! The sentence every message about a copy `prune --toolchain` moved aside gives,
//! for each thing this reader can say about the run that moved it.
//! Why:
//! One sentence for all of them promised a removal no run makes in two states
//! (M1 of the second-pass read of `0.2.7-alpha.32`):
//! no run removes a name that carries no boot and no process namespace,
//! and only a run of the boot that wrote the name removes that one before a reboot.
//! A person reading the line waits for the run it names,
//! so each answer's sentence is held whole here,
//! because a clause dropped from one of them promises a removal a run cannot make:
//! the reads a run makes first,
//! and the states in which no run removes the copy at all.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-words-about-a-copy-moved-aside-tests.ts
//! test('each answer about the run that moved a copy aside names the run that removes it');
//! ```

/// Imports what this reader can say about the run that moved a copy aside,
/// and why it can say nothing.
use super::super::archive_staging::{
    Liveness,
    WhyItCannotBeJudged,
};
/// Imports the sentence itself.
use super::super::prune_cargo::what_a_later_prune_does_with_a_copy_it_moved_aside;

/// What:
/// The clause every answer ends with,
/// which says what deleting the copy by hand costs.
/// Why:
/// The copy was decided against before it was moved,
/// so a person who deletes it takes nothing a prune keeps;
/// the old line said deleting it "loses whatever that name holds",
/// which told a person the price was unknown when it is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COSTS_NOTHING = 'deleting it by hand loses nothing a prune would keep, \
///   because the run that moved it aside chose to delete this copy whatever the known locks say';
/// ```
const COSTS_NOTHING: &str = "deleting it by hand loses nothing a prune would keep, \
     because the run that moved it aside chose to delete this copy whatever the known locks say";

/// Each answer about a copy a prune moved aside is the sentence held here,
/// whole,
/// so no clause of one can be dropped without this control failing.
/// The answers are the reasons the judge beside this test gives for concluding nothing,
/// and the one a run this process still holds is answered by,
/// which is the failure that leaves a copy of its own.
#[test]
fn each_answer_about_the_run_that_moved_a_copy_aside_names_the_run_that_removes_it() {
    // What: the sentence for each answer, as the failure and the line print it.
    // Why: a run's own copy goes to a run of its own namespace once it has ended, and a copy no run can judge is
    //  answered by what its name carries and by what a reader must be able to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answers = [
    //   ['running', "a prune --toolchain of this process namespace removes it once the run that moved it aside has ended, ..."],
    //   ['gone', theSameSentence],
    //   [{ unknown: 'this-run-cannot-place-itself' }, 'this run cannot read its own boot or its own process namespace, ...'],
    //   ...
    // ];
    // ```
    let answers: [(Liveness, &str); 7] = [
        (
            Liveness::Running,
            "a `prune --toolchain` of this process namespace removes it \
             once the run that moved it aside has ended, \
             when its read of that run's record and of its own boot and process namespace answer, \
             and any prune after a reboot that can read its own boot and process namespace removes it",
        ),
        (
            Liveness::Gone,
            "a `prune --toolchain` of this process namespace removes it \
             once the run that moved it aside has ended, \
             when its read of that run's record and of its own boot and process namespace answer, \
             and any prune after a reboot that can read its own boot and process namespace removes it",
        ),
        (
            Liveness::Unknown(WhyItCannotBeJudged::ThisRunCannotPlaceItself),
            "this run cannot read its own boot or its own process namespace, \
             so it judges no name at all, \
             and a prune that can read both judges this one by the facts its name carries",
        ),
        (
            Liveness::Unknown(WhyItCannotBeJudged::TheNameCarriesNoBootOrNamespace),
            "no `prune --toolchain` removes it, \
             not even after a reboot, \
             because its name carries no boot and no process namespace to judge the run that moved it aside by",
        ),
        (
            Liveness::Unknown(WhyItCannotBeJudged::TheNameCarriesNoStartTime),
            "no `prune --toolchain` in this boot removes it, \
             because the name carries no start time to judge the run that moved it aside by, \
             and a prune after a reboot that can read its own boot and process namespace removes it",
        ),
        (
            Liveness::Unknown(WhyItCannotBeJudged::TheNameIsOfAnotherProcessNamespace),
            "no `prune --toolchain` of this process namespace judges it before a reboot, \
             a prune in the namespace that wrote it removes it once that run has ended \
             when its reads of that run and of its own boot and process namespace answer, \
             and a prune after a reboot that can read its own boot and process namespace removes it",
        ),
        (
            Liveness::Unknown(WhyItCannotBeJudged::TheRecordCannotBeRead),
            "a `prune --toolchain` whose read of that process's record answers removes it \
             once the run that moved it aside has ended, \
             when it can read its own boot and process namespace, \
             and a prune after a reboot that can read both removes it too, \
             and this run's read of the record said nothing",
        ),
    ];
    assert_eq!(
        answers.len(),
        7,
        "the table covers every answer a judge can give, and one state's sentence for both answers that share it"
    );
    // What: every answer's whole sentence against the function, and the clause about deleting the copy by hand.
    // Why: a clause dropped from a sentence is a promise about a run that does not come,
    //  so each is held as the exact text a person reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [judged, who] of answers) {
    //   expect(whatALaterPruneDoesWithACopyItMovedAside(judged)).toBe(`${who}; ${COSTS_NOTHING}`);
    // }
    // ```
    for (judged, who) in answers {
        let sentence: String = what_a_later_prune_does_with_a_copy_it_moved_aside(judged);
        assert_eq!(
            sentence,
            format!("{who}; {COSTS_NOTHING}"),
            "the sentence for {judged:?} is the one held here, whole"
        );
    }
    // What: the answers whose sentences differ, beside each other.
    // Why: two states that named the same run would make a reader wait for a run that never comes,
    //  and the two the finding named are the pair that must differ most plainly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(new Set(sentences).size).toBe(6);
    // ```
    let sentences: [String; 6] = [
        what_a_later_prune_does_with_a_copy_it_moved_aside(Liveness::Running),
        what_a_later_prune_does_with_a_copy_it_moved_aside(Liveness::Unknown(
            WhyItCannotBeJudged::ThisRunCannotPlaceItself,
        )),
        what_a_later_prune_does_with_a_copy_it_moved_aside(Liveness::Unknown(
            WhyItCannotBeJudged::TheNameCarriesNoBootOrNamespace,
        )),
        what_a_later_prune_does_with_a_copy_it_moved_aside(Liveness::Unknown(
            WhyItCannotBeJudged::TheNameCarriesNoStartTime,
        )),
        what_a_later_prune_does_with_a_copy_it_moved_aside(Liveness::Unknown(
            WhyItCannotBeJudged::TheNameIsOfAnotherProcessNamespace,
        )),
        what_a_later_prune_does_with_a_copy_it_moved_aside(Liveness::Unknown(
            WhyItCannotBeJudged::TheRecordCannotBeRead,
        )),
    ];
    for (index, sentence) in sentences.iter().enumerate() {
        assert!(
            sentences
                .iter()
                .skip(index + 1)
                .all(|other| return other != sentence),
            "no two answers about who removes a copy are the same sentence: {sentence}"
        );
    }
    // What: the two claims the states without a remover make, and the one a run that cannot place itself avoids.
    // Why: these are the clauses M1 is about, so each is read for the thing it says rather than only for its text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(noPlace).toContain('no prune --toolchain removes it, not even after a reboot');
    // expect(blind).not.toContain('removes it');
    // expect(otherNamespace).toContain('before a reboot');
    // ```
    let no_place: &String = &sentences[2];
    assert!(
        no_place.contains("no `prune --toolchain` removes it, not even after a reboot"),
        "a name that carries no place is removed by no run, after a reboot least of all: {no_place}"
    );
    let blind: &String = &sentences[1];
    assert!(
        !blind.contains("removes it"),
        "a run that cannot place itself says what a reader of both facts does, not who removes the copy: {blind}"
    );
    let another_namespace: &String = &sentences[4];
    assert!(
        another_namespace.contains("judges it before a reboot"),
        "a run of this namespace judges that name before a reboot and not after one: {another_namespace}"
    );
}

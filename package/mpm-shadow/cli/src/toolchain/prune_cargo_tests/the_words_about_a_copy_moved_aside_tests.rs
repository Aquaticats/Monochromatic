//! What:
//! The sentence every message about a copy `prune --toolchain` moved aside gives,
//! for each thing this reader can say about the run that moved it.
//! Why:
//! One sentence for all of them promised a removal no run makes in two states
//! (M1 of the second-pass read of `0.2.7-alpha.32`):
//! no run removes a name that carries no boot and no process namespace,
//! and only a run in the namespace that wrote the name removes that one.
//! A person reading the line waits for the run it names,
//! so the sentence each answer gives is held here,
//! where the words for each answer live.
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

/// Each answer about a copy a prune moved aside names the run that removes it,
/// and the answers that name different runs are different sentences.
/// The answers are the reasons the judge beside this test gives for concluding nothing,
/// and the one a run that still holds the copy is answered by.
#[test]
fn each_answer_about_the_run_that_moved_a_copy_aside_names_the_run_that_removes_it() {
    // What: the answer for a copy whose remover this run still holds, and for one that has ended.
    // Why: the failed removal that leaves a copy of this run's own asks about this run,
    //  so that answer is the one its failure prints, and the next run here removes the copy either way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = whatALaterPruneDoesWithACopyItMovedAside('running');
    // expect(held).toContain('of this process namespace removes it once the run that moved it aside has ended');
    // expect(held).toContain("when its read of that run's record and of its own boot and process namespace answer");
    // expect(whatALaterPruneDoesWithACopyItMovedAside('gone')).toBe(held);
    // ```
    let held: String = what_a_later_prune_does_with_a_copy_it_moved_aside(Liveness::Running);
    assert!(
        held.contains("of this process namespace removes it once the run that moved it aside has ended"),
        "a copy this run still holds is removed by a run of this process namespace once this run ends: {held}"
    );
    assert!(
        held.contains(
            "when its read of that run's record and of its own boot and process namespace answer"
        ),
        "that run reads three facts before it removes anything, and the sentence names them: {held}"
    );
    assert!(
        held.contains("after a reboot that can read its own boot and process namespace removes it"),
        "a reboot ends this run, so a prune after one removes it once it reads its own place: {held}"
    );
    assert_eq!(
        what_a_later_prune_does_with_a_copy_it_moved_aside(Liveness::Gone),
        held,
        "a run that has ended and one that still holds the copy are removed by the same run"
    );
    // What: the answer for a name no run can place, which M1 found the old line promised a removal for.
    // Why: no boot differs from a name that carries none, so not even a reboot makes a run judge it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const noPlace = whatALaterPruneDoesWithACopyItMovedAside({ unknown: 'the-name-carries-no-boot-or-namespace' });
    // expect(noPlace).toContain('no prune --toolchain removes it, not even after a reboot');
    // ```
    let no_place: String = what_a_later_prune_does_with_a_copy_it_moved_aside(Liveness::Unknown(
        WhyItCannotBeJudged::TheNameCarriesNoBootOrNamespace,
    ));
    assert!(
        no_place.contains("no `prune --toolchain` removes it, not even after a reboot"),
        "a name that carries no place is removed by no run, after a reboot least of all: {no_place}"
    );
    // What: the answer for a name of this boot that carries no start time,
    //  which a reboot does place.
    // Why: a run of this boot reads the zero as a moment nobody reported and concludes nothing,
    //  while a run after a reboot judges the name by its boot alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const noStart = whatALaterPruneDoesWithACopyItMovedAside({ unknown: 'the-name-carries-no-start-time' });
    // expect(noStart).toContain('no prune --toolchain in this boot removes it');
    // expect(noStart).toContain('a prune after a reboot that can read its own boot and process namespace removes it');
    // ```
    let no_start_time: String =
        what_a_later_prune_does_with_a_copy_it_moved_aside(Liveness::Unknown(
            WhyItCannotBeJudged::TheNameCarriesNoStartTime,
        ));
    assert!(
        no_start_time.contains("no `prune --toolchain` in this boot removes it"),
        "no run of this boot judges a name whose start time is the zero: {no_start_time}"
    );
    assert!(
        no_start_time
            .contains("after a reboot that can read its own boot and process namespace removes it"),
        "and a run after a reboot judges it by the boot, which is another one by then: {no_start_time}"
    );
    // What: the answer for a name another process namespace wrote, which M1 found this namespace's runs promised
    //  to remove.
    // Why: process numbers mean one thing inside the namespace that gave them out,
    //  so the run that removes the copy is one in that namespace, beside a reboot that ends it either way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const elsewhere = whatALaterPruneDoesWithACopyItMovedAside({ unknown: 'the-name-is-of-another-process-namespace' });
    // expect(elsewhere).toContain('a prune in the namespace that wrote it removes it');
    // expect(elsewhere).toContain('no prune --toolchain of this process namespace judges it before a reboot');
    // ```
    let another_namespace: String =
        what_a_later_prune_does_with_a_copy_it_moved_aside(Liveness::Unknown(
            WhyItCannotBeJudged::TheNameIsOfAnotherProcessNamespace,
        ));
    assert!(
        another_namespace.contains("a prune in the namespace that wrote it removes it"),
        "the run that removes such a copy is one in the namespace that wrote the name: {another_namespace}"
    );
    assert!(
        another_namespace.contains(
            "no `prune --toolchain` of this process namespace judges it before a reboot"
        ),
        "and this namespace's runs never do before a reboot, which is when the boot still matches: {another_namespace}"
    );
    assert!(
        another_namespace.contains("a prune after a reboot that can read its own boot and process namespace"),
        "while a run after a reboot does, because the boot is compared first: {another_namespace}"
    );
    // What: the answer for a copy whose record this run could not read.
    // Why: an unreadable record is not a dead process,
    //  so the sentence names a read that answers rather than this run's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unreadable = whatALaterPruneDoesWithACopyItMovedAside({ unknown: 'the-record-cannot-be-read' });
    // expect(unreadable).toContain('whose read of that process\'s record answers removes it');
    // expect(unreadable).toContain("this run's read of the record said nothing");
    // ```
    let unreadable: String = what_a_later_prune_does_with_a_copy_it_moved_aside(Liveness::Unknown(
        WhyItCannotBeJudged::TheRecordCannotBeRead,
    ));
    assert!(
        unreadable.contains("whose read of that process's record answers removes it"),
        "the run that removes it is one whose read answers: {unreadable}"
    );
    assert!(
        unreadable.contains("when it can read its own boot and process namespace"),
        "and that run reads its own place as well, which the sentence names: {unreadable}"
    );
    assert!(
        unreadable.contains("this run's read of the record said nothing"),
        "and this run's read did not: {unreadable}"
    );
    // What: the answer for a copy this run cannot place, because it cannot read its own boot or namespace.
    // Why: this run judges no name at all in that state,
    //  so the sentence names a run that can read both and claims no reboot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blind = whatALaterPruneDoesWithACopyItMovedAside({ unknown: 'this-run-cannot-place-itself' });
    // expect(blind).toContain('so it judges no name at all');
    // expect(blind).toContain('a prune that can read both judges this one by the facts its name carries');
    // ```
    let blind: String = what_a_later_prune_does_with_a_copy_it_moved_aside(Liveness::Unknown(
        WhyItCannotBeJudged::ThisRunCannotPlaceItself,
    ));
    assert!(
        blind.contains("so it judges no name at all"),
        "the sentence says why this run is no remover: {blind}"
    );
    assert!(
        blind.contains("a prune that can read both judges this one by the facts its name carries"),
        "and it promises no removal, because the missing facts are this reader's and not the name's: {blind}"
    );
    assert!(
        !blind.contains("removes it"),
        "a run that cannot place itself cannot say who removes a name it never judged: {blind}"
    );
    // What: the five sentences beside the one a run this process holds gives.
    // Why: two states that name the same run would make a reader wait for a run that never comes,
    //  and one state whose sentence another's copy would promise exactly that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sentences = [held, blind, noPlace, noStart, elsewhere, unreadable];
    // expect(new Set(sentences).size).toBe(sentences.length);
    // ```
    let sentences: [String; 6] = [
        held,
        blind,
        no_place,
        no_start_time,
        another_namespace,
        unreadable,
    ];
    for (index, sentence) in sentences.iter().enumerate() {
        assert!(
            sentences
                .iter()
                .skip(index + 1)
                .all(|other| return other != sentence),
            "no two answers about who removes a copy are the same sentence: {sentence}"
        );
        // What: the clause about deleting the copy by hand, which every answer ends with.
        // Why: the old line called that price unknown for a copy the run had already decided against.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(sentence.endsWith(COSTS_NOTHING)).toBe(true);
        // ```
        assert!(
            sentence.ends_with(COSTS_NOTHING),
            "every answer says what deleting the copy by hand costs: {sentence}"
        );
    }
}

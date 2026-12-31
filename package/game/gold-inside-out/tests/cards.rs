//! Which graphics card draws,
//! on made-up computers.

use monochromatic_empty_home as _;

use gold_inside_out::cards::*;

fn card(name: &str, sort: Sort, total: u64, free: impl Into<Option<u64>>) -> Card {
    Card { name: name.into(), sort, total, free: free.into(), shows: true, usual: false }
}
fn usual(c: Card) -> Card {
    Card { usual: true, ..c }
}
fn blind(c: Card) -> Card {
    Card { shows: false, ..c }
}
fn soft() -> Card {
    card("llvmpipe", Sort::Software, 64_000, 60_000)
}
#[track_caller]
fn goes(cards: &[Card], name: &str, small: bool, why: Why) {
    let c = choose(cards).expect("a choice");
    assert_eq!((cards[c.card].name.as_str(), c.small, c.why), (name, small, why), "{}", line(cards, &c));
}

#[test]
fn the_usual_card_stays_while_it_has_room() {
    let other = card("Other", Sort::Card, 24_000, 23_000);
    goes(&[usual(card("Big", Sort::Card, 8_000, 6_000)), other.clone(), soft()], "Big", false, Why::Usual);
    goes(&[other.clone(), usual(card("Big", Sort::Card, 8_000, FULL))], "Big", false, Why::Usual);
    // Nobody knows how much is free: no reason to change anything.
    goes(&[usual(card("Quiet", Sort::Card, 8_000, None)), other], "Quiet", false, Why::Usual);
    // The only one there is.
    goes(&[usual(card("Iris", Sort::BuiltIn, 16_000, 9_000)), soft()], "Iris", false, Why::Usual);
}

#[test]
fn a_full_card_hands_over_to_another_with_room() {
    let full = usual(card("Full", Sort::Card, 24_000, FULL - 1));
    let (one, two) = (card("One", Sort::Card, 8_000, 3_000), card("Two", Sort::Card, 8_000, 7_000));
    goes(&[full.clone(), one.clone(), two.clone(), soft()], "Two", false, Why::Another);
    goes(&[two, full.clone(), one], "Two", false, Why::Another);
    // Two alike: the first.
    let same = card("Same", Sort::Card, 8_000, 7_000);
    let list = [full, same.clone(), same];
    assert_eq!(choose(&list).unwrap().card, 1);
}

#[test]
fn then_come_small_pictures_then_the_built_in_card() {
    let tight = usual(card("Tight", Sort::Card, 4_000, SMALL + 50));
    let built = card("Built", Sort::BuiltIn, 32_000, 20_000);
    let poor = card("Poor", Sort::Card, 2_000, 300);
    goes(&[tight, built.clone(), poor.clone(), soft()], "Tight", true, Why::Smaller);
    let gone = usual(card("Gone", Sort::Card, 4_000, 100));
    goes(&[gone.clone(), built, poor.clone(), soft()], "Built", false, Why::BuiltIn);
    goes(&[gone.clone(), card("Built", Sort::BuiltIn, 4_000, SMALL), poor.clone()], "Built", true, Why::BuiltIn);
    // Nothing fits at all: the one with the most, and never the processor while there is a card.
    goes(&[gone, poor, soft()], "Poor", true, Why::Most);
}

#[test]
fn a_card_that_cannot_show_a_window_is_never_taken() {
    let gone = usual(card("Gone", Sort::Card, 4_000, 100));
    let far = blind(card("Far", Sort::Card, 48_000, 47_000));
    goes(&[gone.clone(), far.clone(), card("Built", Sort::BuiltIn, 16_000, 9_000)], "Built", false, Why::BuiltIn);
    goes(&[far.clone(), usual(card("Tight", Sort::Card, 4_000, SMALL))], "Tight", true, Why::Smaller);
    // Not even the usual one.
    goes(&[usual(far.clone()), card("Near", Sort::Card, 8_000, 5_000)], "Near", false, Why::Another);
    // None that is known to work: hands off.
    assert_eq!(choose(&[usual(far.clone()), far]), None);
    assert_eq!(choose(&[]), None);
}

#[test]
fn the_processor_draws_only_when_there_is_nothing_else() {
    goes(&[usual(soft())], "llvmpipe", false, Why::Usual);
    // Some systems name it first even so.
    goes(&[usual(soft()), card("Built", Sort::BuiltIn, 16_000, 9_000)], "Built", false, Why::BuiltIn);
    goes(&[usual(soft()), card("Built", Sort::BuiltIn, 1_000, 200)], "Built", true, Why::Most);
}

#[test]
fn the_line_names_every_card() {
    let cards = [usual(card("Full", Sort::Card, 24_576, 512)), card("Free", Sort::Card, 8_192, 7_168), blind(card("Far", Sort::Card, 8_192, None))];
    let l = line(&cards, &choose(&cards).unwrap());
    assert_eq!(l, "Graphics: Free (7.0 of 8.0 GB free): your usual card is short of free memory. Also here: Full (0.5 of 24.0 GB free), Far (8.0 GB, free memory unknown, cannot show a window here).");
    assert!(!l.contains('\n'));
}

//! When two people changed the same file, this merges the text, tries again word by word, and finishes a merge a dead process left half done.

pub mod merging_text_by_line_and_by_word;
pub mod recovering_a_merge_that_was_cut_short;
pub mod rerunning_a_merge_word_by_word;

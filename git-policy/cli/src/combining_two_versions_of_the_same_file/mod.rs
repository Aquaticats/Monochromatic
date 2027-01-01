//! When two people changed the same file,
//! this merges the text,
//! tries again word by word,
//! and finishes a merge a dead process left half done.

pub mod merging_text_by_line_and_by_word;
pub mod rerunning_a_merge_word_by_word;
pub mod the_record_and_the_words_of_a_merge_in_isolation;

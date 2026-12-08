//! Git keeps commits and settings as files in the hidden .git folder; this reads them directly, which is faster than starting Git.

pub mod reading_branches_tags_and_markers;

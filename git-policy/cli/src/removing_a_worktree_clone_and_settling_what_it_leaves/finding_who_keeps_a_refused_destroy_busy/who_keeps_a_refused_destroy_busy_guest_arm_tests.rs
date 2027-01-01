//! What:
//!  The guest arm of the search for who keeps a refused dataset busy:
//!  over a real pool's dataset that `zfs destroy` refused,
//!  it prints the report a person would read.
//! Why:
//!  Only a real kernel shows that an overlay keeps a dataset busy after its unmount,
//!  and what that overlay's row in the mount table looks like.
//!  The arm runs in a guest of its own with a pool on a file,
//!  never on this computer's pool,
//!  so it is skipped unless it is asked for by name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! it.skip('names who keeps the dataset', () => console.log(theLinesAbout(whoKeepsItBusy(fromEnv()))));
//! ```

use super::{
    SEARCH_BOUND,
    TheRefusedDestroySearch,
    who_keeps_it_busy,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finding_who_keeps_a_refused_destroy_busy::the_words_about_who_keeps_a_dataset_busy::the_lines_about;
use std::path::{
    Path,
    PathBuf,
};

/// Prints the report for the dataset and the folder the guest names in the environment.
#[test]
#[ignore = "needs a guest with a real pool"]
fn guest_arm_prints_who_keeps_the_dataset_named_by_the_environment() {
    let dataset: String =
        std::env::var("REFUSED_DESTROY_GUEST_DATASET").expect("the guest names the dataset");
    let place: String =
        std::env::var("REFUSED_DESTROY_GUEST_PLACE").expect("the guest names the folder");
    let found = who_keeps_it_busy(&TheRefusedDestroySearch {
        proc_root: Path::new("/proc"),
        dataset: dataset.as_str(),
        places: &[PathBuf::from(place)],
        bound: SEARCH_BOUND,
    });
    println!("GUEST-REPORT-BEGIN");
    println!("{}", the_lines_about(&found).join("\n"));
    println!("GUEST-REPORT-END");
}

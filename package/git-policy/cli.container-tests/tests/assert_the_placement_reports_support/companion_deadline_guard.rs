//! Guards that read the companion deadline's cost page and its own documentation.

use std::fs;
use std::path::Path;

/// The cost page the companion deadline cites.
pub const COST_PAGE_PATH: &str = "doc/planning/cli-git-zfs-account-companion-cost.md";

/// The constant's own source file.
pub const DEADLINE_SOURCE_PATH: &str = "package/git-policy/cli/src/making_and_mounting_a_worktree_clone/the_account_companion_of_the_zfs_add/companion_deadline.rs";

/// The heading the page gained for the guest arm's figures.
pub const GUEST_ARM_HEADING: &str = "### The companion in a guest that builds beside it";

/// The words the guest arm's output lines begin with.
pub const GUEST_RATIO_LINE: &str = "COMPANION GUEST COST ratio-range=";

/// The sentence that gives every ratio its idle-guest denominator.
pub const DENOMINATOR_SENTENCE: &str = "of the same probe on an idle guest";

/// The words of the constant's doc that cite the guest timing beside the host's.
pub const GUEST_CITATION: &str = "in a guest that builds beside it";

/// Find the missing needles in one text below a repository root.
fn missing_texts(
    repository_root: &Path,
    relative: &str,
    needles: &[&str],
) -> Vec<String> {
    let path = repository_root.join(relative);
    let text: String = match fs::read_to_string(path.as_path()) {
        Ok(read) => read,
        Err(error) => {
            return vec![format!(
                "{} could not be read: {error}",
                path.to_string_lossy()
            )];
        }
    };
    let mut findings: Vec<String> = Vec::new();
    for needle in needles {
        if !text.contains(needle) {
            findings.push(format!("{relative} does not contain {needle:?}"));
        }
    }
    return findings;
}

/// Findings for the guest arm's heading on the cost page.
pub fn guest_arm_heading_findings(repository_root: &Path) -> Vec<String> {
    return missing_texts(repository_root, COST_PAGE_PATH, &[GUEST_ARM_HEADING]);
}

/// Findings for the guest ratio range line and the idle-guest denominator.
pub fn guest_ratio_and_denominator_findings(repository_root: &Path) -> Vec<String> {
    return missing_texts(
        repository_root,
        COST_PAGE_PATH,
        &[GUEST_RATIO_LINE, DENOMINATOR_SENTENCE],
    );
}

/// Findings for the guest timing citation in the constant's own source.
pub fn deadline_citation_findings(repository_root: &Path) -> Vec<String> {
    return missing_texts(repository_root, DEADLINE_SOURCE_PATH, &[GUEST_CITATION]);
}

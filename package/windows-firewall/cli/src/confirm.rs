//! Applying a plan, with the dry-run and confirmation gates in front of it.
//!
//! Every mutating command funnels through [`execute`], so `--dry-run` and the
//! large-change prompt cannot be forgotten by a command that adds them later.

use std::io::{IsTerminal, Write};

use wfwc_core::Result;
use wfwc_core::backend::FirewallBackend;
use wfwc_core::elevation::is_elevated;
use wfwc_core::error::WfwcError;
use wfwc_core::guard;
use wfwc_core::plan::{Applied, Plan, apply};

use crate::cli::ApplyOptions;

/// Run a plan, honouring `--dry-run` and prompting when it is large.
///
/// Returns `None` when nothing was applied (dry run, empty plan, or the user
/// declined), so the caller can word its summary accordingly.
pub fn execute(
    firewall: &dyn FirewallBackend,
    plan: &Plan,
    apply_options: &ApplyOptions,
    operation: &'static str,
) -> Result<Option<Applied>> {
    if plan.is_empty() {
        outln!("nothing to do");
        return Ok(None);
    }

    outln!("{}", plan.describe());

    if apply_options.dry_run {
        outln!("\n(dry run — nothing was changed)");
        return Ok(None);
    }

    // Checked here rather than left to an E_ACCESSDENIED partway through. A plan
    // that fails at rule 40 of 120 leaves the firewall in a state nobody asked
    // for and nobody saw coming.
    if !is_elevated() {
        return Err(WfwcError::NotElevated(operation));
    }

    if guard::needs_confirmation(plan)
        && !apply_options.yes
        && !prompt(&format!(
            "\napply {} change(s) to the Windows Firewall?",
            plan.len()
        ))?
    {
        outln!("aborted — nothing was changed");
        return Ok(None);
    }

    let applied = apply(firewall, plan)?;
    outln!(
        "\napplied: {} added, {} removed",
        applied.added, applied.removed
    );
    Ok(Some(applied))
}

/// Ask a yes/no question on the terminal.
///
/// Returns `false` when stdin is not a terminal — a piped or scheduled
/// invocation cannot answer, and silently proceeding with a large firewall
/// change because nobody was there to object is the wrong default. Scripts pass
/// `--yes` to say so explicitly.
fn prompt(question: &str) -> Result<bool> {
    if !std::io::stdin().is_terminal() {
        outln!("{question} [not a terminal — refusing; pass --yes to proceed]");
        return Ok(false);
    }

    out!("{question} [y/N] ");
    std::io::stdout().flush()?;

    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    Ok(matches!(line.trim().to_lowercase().as_str(), "y" | "yes"))
}

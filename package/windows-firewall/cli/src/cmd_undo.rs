//! `wfwc undo`.

use wfwc_core::Result;
use wfwc_core::backend::FirewallBackend;
use wfwc_core::journal;

use crate::args::UndoArgs;
use crate::output::{
    self,
    GOOD,
    local_time,
    paint,
};

/// `undo`.
pub fn undo(
    firewall: &dyn FirewallBackend,
    args: &UndoArgs,
    json: bool,
) -> Result<()> {
    if args.list {
        let changes = journal::read(&journal::path())?;
        if json {
            return output::json(&changes);
        }
        if changes.is_empty() {
            outln!("no changes are recorded");
        }
        for change in changes.iter().rev() {
            outln!("{}  {}", local_time(&change.at), change.what);
        }
        return Ok(());
    }
    let change = journal::undo_last(firewall, &journal::path())?;
    if let Some(watches) = &change.folders {
        let mut config = wfwc_core::config_store::load()?;
        config.watches = watches.clone();
        wfwc_core::config_store::save(&config)?;
        let report = wfwc_core::sweep::sweep(firewall, &config)?;
        wfwc_core::plan::apply(firewall, &report.plan)?;
    }
    if json {
        return output::json(&change);
    }
    outln!(
        "{} undid \"{}\" from {}",
        paint(GOOD, "done:"),
        change.what,
        local_time(&change.at)
    );
    return Ok(());
}

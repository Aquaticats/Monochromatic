//! `wfwc sync`.

/// Used by the sync command below.
use wfwc_core::Result;
/// Used by the sync command below.
use wfwc_core::backend::FirewallBackend;
/// Used by the sync command below.
use wfwc_core::config_store;
/// Used by the sync command below.
use wfwc_core::plan::{
    Plan,
    apply,
};
/// Used by the sync command below.
use wfwc_core::sweep::sweep;

/// Used by the sync command below.
use crate::args::ApplyArgs;
/// Used by the sync command below.
use crate::cmd_folders::notes;
/// Used by the sync command below.
use crate::output::{
    self,
    GOOD,
    paint,
};

/// What:
/// `fn sync` looks through every folder rule again,
/// through the service when it is running.
/// Why:
/// `wfwc sync` reconciles on demand when the service is absent or stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sync(firewall: FirewallBackend, args: ApplyArgs, json: boolean): void;
/// ```
pub fn sync(
    firewall: &dyn FirewallBackend,
    args: &ApplyArgs,
    json: bool,
) -> Result<()> {
    // `config_store::load()?` loads all stored folder rules.
    // Creating the folder also puts its permissions back, which is what `status` and the service tell people to run this for.
    if !args.dry_run {
        config_store::ensure_data_dir()?;
    }
    let config = config_store::load()?;
    if config.watches.is_empty() {
        outln!("there are no folder rules");
        return Ok(());
    }
    // `if !args.dry_run && crate::ipc_client::request_sync()` asks the running service to reconcile and stops if it accepted.
    if !args.dry_run && crate::ipc_client::request_sync() {
        outln!(
            "{} the background service is updating the folder rules",
            paint(GOOD, "done:")
        );
        return Ok(());
    }
    // `sweep(firewall, &config)?` scans the folder rules in-process when the service did not take over.
    let report = sweep(firewall, &config)?;
    notes(&report);
    if args.dry_run {
        outln!("{}", report.plan.describe());
        return Ok(());
    }
    // What: `if report.plan == Plan::new() { Default::default() } else { apply(firewall, &report.plan)? }` skips applying an empty plan; `Default::default()` creates a zero-valued apply result.
    // Why: an unchanged folder list should not touch the firewall.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const applied = plan.isEmpty() ? { added: 0, removed: 0 } : applyPlan(firewall, plan);
    // ```
    let applied = if report.plan == Plan::new() {
        Default::default()
    } else {
        apply(firewall, &report.plan)?
    };
    if json {
        // `BTreeMap::from([...])` builds the two-field JSON object; both integer counts are copied into it.
        return output::json(&std::collections::BTreeMap::from([
            ("added", applied.added),
            ("removed", applied.removed),
        ]));
    }
    outln!(
        "{} {} Windows rules added, {} removed",
        paint(GOOD, "done:"),
        applied.added,
        applied.removed
    );
    return Ok(());
}

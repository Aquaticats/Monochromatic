//! `wfwc explain <path>` — why is this file covered, or not?
//!
//! With nested watches, precedence decides the outcome, and a precedence system
//! nobody can interrogate is a precedence system nobody can trust. This is the
//! command that answers "why did Adobe get a block rule when Program Files is
//! allowlisted".

use wfwc_core::Result;
use wfwc_core::backend::FirewallBackend;
use wfwc_core::config_store;
use wfwc_core::identity::{Classification, classify};
use wfwc_core::model::{Action, Origin};
use wfwc_core::reconcile::explain;
use wfwc_core::scan_path::strip_verbatim;

use crate::cli::ExplainArgs;

pub fn run(firewall: &dyn FirewallBackend, args: &ExplainArgs, _json: bool) -> Result<()> {
    // Two forms, and they must not be conflated — the same distinction the
    // walker makes.
    //
    // `logical` is the path as typed, made absolute but with links left alone:
    // ownership is judged on this, because that is the path a watch contains. An
    // earlier version canonicalised first and then reported "not covered by any
    // watch" for a file that plainly was, because the resolved path lives outside
    // the watched directory.
    //
    // `real` is the resolved path: what any rule actually names.
    let logical = std::path::absolute(&args.path).unwrap_or_else(|_| args.path.clone());
    let real = std::fs::canonicalize(&args.path)
        .map(|p| strip_verbatim(&p))
        .unwrap_or_else(|_| logical.clone());

    outln!("{}", logical.display());
    if real != logical {
        outln!("  resolves to {}", real.display());
        outln!("  (rules name the resolved path — that is what the firewall matches)");
    }
    outln!();

    let cfg = config_store::load()?;
    let explanation = explain(&cfg.watches, &logical)?;

    match explanation.owner {
        Some(w) => {
            outln!("owned by watch {} [{}]", w.display(), w.id);
            outln!("  root      {}", w.root);
            outln!(
                "  policy    {} {}",
                w.directions
                    .iter()
                    .map(|d| d.token())
                    .collect::<Vec<_>>()
                    .join("+"),
                w.action.token()
            );
            outln!("  profiles  {}", w.profiles.label());

            // Under default-deny outbound a block rule is redundant — the file
            // would be blocked anyway by falling through. Saying so is the
            // difference between the user understanding their config and merely
            // observing it.
            if w.action == Action::Block {
                let redundant: Vec<String> = firewall
                    .policy()?
                    .iter()
                    .filter(|p| {
                        p.default_outbound == Action::Block && w.profiles.contains(p.profile)
                    })
                    .map(|p| p.profile.label())
                    .collect();
                if !redundant.is_empty() {
                    outln!(
                        "\n  note: outbound is already blocked by default on {} —\n\
                         \x20       this block rule is belt and braces there, not load-bearing",
                        redundant.join(", ")
                    );
                }
            } else {
                let ineffective: Vec<String> = firewall
                    .policy()?
                    .iter()
                    .filter(|p| {
                        p.default_outbound == Action::Allow && w.profiles.contains(p.profile)
                    })
                    .map(|p| p.profile.label())
                    .collect();
                if !ineffective.is_empty() {
                    outln!(
                        "\n  warning: outbound is allowed by default on {} —\n\
                         \x20         this allow rule has no effect there",
                        ineffective.join(", ")
                    );
                }
            }
        }
        None => {
            outln!("not covered by any watch");
            if explanation.rejected.is_empty() {
                outln!("  no watch's directory contains this path");
            }
        }
    }

    if !explanation.rejected.is_empty() {
        outln!("\nwatches that contain this path but did not claim it:");
        for (w, why) in &explanation.rejected {
            outln!("  {} [{}]  {}", w.display(), w.id, why);
        }
    }

    // What actually exists on the machine right now, which may differ from the
    // above if a sweep has not been run since the config changed. Matched on the
    // resolved path, because that is the form rules are written in.
    let folded = real.to_string_lossy().to_lowercase();
    let live: Vec<_> = firewall
        .list_rules()?
        .into_iter()
        .filter(|r| {
            r.program
                .as_deref()
                .is_some_and(|p| p.to_lowercase() == folded)
        })
        .collect();

    outln!("\nfirewall rules currently naming this path: {}", live.len());
    for rule in &live {
        let tag = match classify(rule) {
            Classification::Managed(id) => match id.meta.origin {
                Origin::Manual => "wfwc, manual".to_string(),
                Origin::Watch { w } => format!("wfwc, watch {w}"),
            },
            Classification::Orphan(_) => "wfwc, unidentifiable (see `wfwc rule prune`)".into(),
            Classification::Foreign => "not wfwc's".into(),
        };
        outln!(
            "  {} {} {}  [{tag}]",
            rule.direction.token(),
            rule.action.token(),
            rule.name
        );
    }

    if live.is_empty() && explanation.owner.is_some() {
        outln!("  (run `wfwc watch sync` to create them)");
    }

    Ok(())
}

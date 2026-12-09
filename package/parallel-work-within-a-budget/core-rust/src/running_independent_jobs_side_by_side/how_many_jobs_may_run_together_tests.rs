//! The worker budget:
//! what bounds it,
//! what never lets it reach zero,
//! and how the host's facts are read.

use super::*;

/// The bytes one item holds in these controls.
const ITEM_BYTES: u64 = 1 << 28;

/// A host with this many threads and this much available memory.
fn host(
    parallelism: usize,
    memory_available: Option<u64>,
) -> HostResources {
    return HostResources {
        parallelism,
        memory_available,
    };
}

/// A request for `items` items on `host` with no ceiling and no cap.
fn request(
    items: usize,
    host: &HostResources,
) -> BudgetRequest<'_> {
    return BudgetRequest {
        items,
        per_item_memory: ITEM_BYTES,
        ceiling: None,
        cap: None,
        host,
    };
}

/// The margin is an eighth of the threads,
/// at least one,
/// and nothing for a process that may run only two.
#[test]
fn the_margin_is_an_eighth_of_the_threads_and_nothing_for_two() {
    assert_eq!(cpu_margin(1), 0);
    assert_eq!(cpu_margin(2), 0);
    assert_eq!(cpu_margin(3), 1);
    assert_eq!(cpu_margin(CPU_MARGIN_DIVISOR), 1);
    assert_eq!(cpu_margin(CPU_MARGIN_DIVISOR * 4), 4);
}

/// With plenty of items and memory the CPUs minus the margin bound the workers.
#[test]
fn the_cpus_minus_the_margin_bound_the_workers() {
    let large: HostResources = host(CPU_MARGIN_DIVISOR * 4, None);
    assert_eq!(
        worker_budget(&request(usize::MAX, &large)),
        large.parallelism - cpu_margin(large.parallelism)
    );
    let small: HostResources = host(2, None);
    assert_eq!(worker_budget(&request(usize::MAX, &small)), 2);
}

/// Fewer items than workers:
/// one worker per item.
#[test]
fn the_items_bound_the_workers() {
    let large: HostResources = host(CPU_MARGIN_DIVISOR * 4, None);
    assert_eq!(worker_budget(&request(3, &large)), 3);
}

/// Memory that is free bounds the workers to the items a share of it holds.
#[test]
fn the_free_memory_bounds_the_workers() {
    let fits: u64 = 5;
    let tight: HostResources = host(
        CPU_MARGIN_DIVISOR * 4,
        Some(ITEM_BYTES * fits * MEMORY_SHARE_DIVISOR),
    );
    assert_eq!(
        worker_budget(&request(usize::MAX, &tight)),
        usize::try_from(fits).expect("a small count")
    );
}

/// A host with almost no memory still runs one item,
/// so the run makes progress.
#[test]
fn a_starved_host_still_gets_one_worker() {
    let starved: HostResources = host(CPU_MARGIN_DIVISOR * 4, Some(0));
    assert_eq!(worker_budget(&request(usize::MAX, &starved)), 1);
    let nothing: HostResources = host(0, None);
    assert_eq!(worker_budget(&request(usize::MAX, &nothing)), 1);
    assert_eq!(worker_budget(&request(0, &nothing)), 1);
}

/// The measured ceiling and the person's cap bound the workers,
/// and the smaller of the two wins.
#[test]
fn the_ceiling_and_the_cap_bound_the_workers() {
    let large: HostResources = host(CPU_MARGIN_DIVISOR * 4, None);
    let ceiling: usize = 4;
    let cap: usize = 2;
    assert_eq!(
        worker_budget(&BudgetRequest {
            ceiling: Some(ceiling),
            ..request(usize::MAX, &large)
        }),
        ceiling
    );
    assert_eq!(
        worker_budget(&BudgetRequest {
            cap: Some(cap),
            ..request(usize::MAX, &large)
        }),
        cap
    );
    assert_eq!(
        worker_budget(&BudgetRequest {
            ceiling: Some(ceiling),
            cap: Some(cap),
            ..request(usize::MAX, &large)
        }),
        cap
    );
    assert_eq!(
        worker_budget(&BudgetRequest {
            ceiling: Some(cap),
            cap: Some(ceiling),
            ..request(usize::MAX, &large)
        }),
        cap
    );
}

/// The real host reports at least one thread.
#[test]
fn this_host_has_a_thread() {
    assert!(HostResources::read().parallelism >= 1);
}

/// What:
///  A batch whose host could not say how much memory is free is bounded by the CPUs and by nothing else:
///  its width is the threads less the margin,
///  which is what a host with more free memory than any item can spend answers too.
/// Why:
///  `memory_available_now` answers `None` when the crate that reads this machine cannot start,
///  and `worker_budget` reads that as no memory bound at all (`by_memory = usize::MAX`),
///  while a failed thread count answers one thread.
///  So the two failures do not fall on the same side:
///  one leaves the width at what the CPUs allow and the other holds it at one.
///  No record decides which side the memory failure belongs on,
///  and a bound there would take the width of every batch of every caller down to one item at a time,
///  which is the owner's choice to make and not this file's:
///  the question,
///  and what each answer costs,
///  wait in `doc/handover/questions-for-the-owner.md`.
///  This control states what the code answers today and claims nothing more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unknown = TheHostOfABatch.Stated({ parallelism: 32, memoryAvailable: undefined });
/// expect(workerBudget({ items: Infinity, host: unknown.now() })).toBe(28);
/// ```
#[test]
fn a_host_whose_memory_could_not_be_read_bounds_no_batch() {
    // What: the host a batch is sized by, stated, holding the value a failed memory reading answers.
    // Why:  the reading is one call to the crate that reads this machine and no seam makes it fail,
    //       so the figure a failure leaves is the one a control can state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unknown = TheHostOfABatch.Stated({ parallelism: CPU_MARGIN_DIVISOR * 4, memoryAvailable: undefined });
    // ```
    let unknown: TheHostOfABatch = TheHostOfABatch::Stated(host(CPU_MARGIN_DIVISOR * 4, None));
    let sized_by: HostResources = unknown.now();
    assert_eq!(
        worker_budget(&request(usize::MAX, &sized_by)),
        sized_by.parallelism - cpu_margin(sized_by.parallelism),
        "a host that could not say how much memory is free lifts the memory bound rather than making it the tightest one"
    );
    // What: the same host with the room for one item, which the memory bound answers.
    // Why:  a control that read only the width above could not tell a missing bound from a bound too tight to see.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(workerBudget({ items: Infinity, host: TheHostOfABatch.Stated({ parallelism: 32, memoryAvailable: ITEM_BYTES * MEMORY_SHARE_DIVISOR }).now() })).toBe(1);
    // ```
    let one_item: TheHostOfABatch = TheHostOfABatch::Stated(host(
        CPU_MARGIN_DIVISOR * 4,
        Some(ITEM_BYTES * MEMORY_SHARE_DIVISOR),
    ));
    assert_eq!(worker_budget(&request(usize::MAX, &one_item.now())), 1);
}

/// File-tree jobs take the host's budget up to their ceiling:
/// the margin and the memory bound them on a small host,
/// the ceiling on a
///  large one.
#[test]
fn sliced_jobs_take_the_budget_up_to_their_ceiling() {
    let ceiling: usize = 8;
    let large: HostResources = host(CPU_MARGIN_DIVISOR * 8, None);
    assert_eq!(sliced_workers(usize::MAX, ceiling, &large), ceiling);
    let small: HostResources = host(ceiling, None);
    assert_eq!(
        sliced_workers(usize::MAX, ceiling, &small),
        ceiling - cpu_margin(ceiling)
    );
    let tight: HostResources = host(
        large.parallelism,
        Some(SLICE_MEMORY * MEMORY_SHARE_DIVISOR * 3),
    );
    assert_eq!(sliced_workers(usize::MAX, ceiling, &tight), 3);
}

/// The owner's ruling of 2026-11-07 ("Memory headroom:
/// sysinfo") moves the reading of the system's available memory and of the
///  control groups' limits to the published crate,
/// so this file holds neither the `/proc/meminfo` label nor the group files.
#[test]
fn the_budget_reads_no_memory_file_itself() {
    let source: &str = include_str!("how_many_jobs_may_run_together.rs");
    let code: String = source
        .lines()
        .filter(|line| {
            return !line.trim_start().starts_with("//");
        })
        .collect::<Vec<&str>>()
        .join("\n");
    // Quoted, so the method call `per_item_memory.max(1)` is not mistaken for the group file `memory.max`.
    for needle in [
        "\"MemAvailable",
        "\"memory.max\"",
        "\"memory.current\"",
        "/proc/meminfo",
    ] {
        assert!(
            !code.contains(needle),
            "how_many_jobs_may_run_together.rs still holds `{needle}`: the memory figures come from the sysinfo crate"
        );
    }
}

/// The available memory the budget reads is a figure no larger than the system's total,
/// and the read gives one on this host.
#[test]
fn the_read_memory_is_a_figure_below_the_system_total() {
    let host: HostResources = HostResources::read();
    let total: u64 = std::fs::read_to_string("/proc/meminfo")
        .expect("meminfo")
        .lines()
        .find_map(|line| {
            return line
                .strip_prefix("MemTotal:")?
                .split_whitespace()
                .next()?
                .parse::<u64>()
                .ok();
        })
        .expect("MemTotal")
        * 1024;
    let available: u64 = host
        .memory_available
        .expect("this host reports its available memory");
    assert!(
        available > 0 && available <= total,
        "{available} of {total}"
    );
}

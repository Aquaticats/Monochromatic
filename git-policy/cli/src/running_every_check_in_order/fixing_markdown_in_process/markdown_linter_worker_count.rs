//! What:
//!  How many workers a parallel batch of Markdown candidates uses.
//! Why:
//!  The count weighs the host's room against what one candidate may hold,
//! which is apart from how a worker lints.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const workers = lintWorkersFor(requests.length);
//! ```

/// What:
///  The largest fixed result the linter may produce,
///  in bytes.
/// Why:
///  It bounds what one candidate holds in memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_FIXED_BYTES } from './markdown_linter_output';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_largest_fixed_file_the_wrapper_accepts::max_fixed_bytes::MAX_FIXED_BYTES;
/// What:
///  The question put to the job budget:
///  how many items there are and what each one needs.
/// Why:
///  The count is asked for in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BudgetRequest } from 'parallel-work-within-a-budget';
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::BudgetRequest;
/// What:
///  The host's processors and memory as read now.
/// Why:
///  The budget is measured against this machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HostResources } from 'parallel-work-within-a-budget';
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::HostResources;
/// What:
///  The function that answers how many jobs may run together.
/// Why:
///  Every parallel part of the program takes its count from this one budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { workerBudget } from 'parallel-work-within-a-budget';
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::worker_budget;

/// What:
///  The number of workers a batch of `items` candidates uses.
/// Why:
///   One candidate or a host whose budget gives one worker stays on the calling thread;
///  a long run works on several files at once.
///  The memory estimate is two `MAX_FIXED_BYTES` bounds,
///  one for the source and one for the fixed result the linter may produce.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lintWorkers = (items) => items <= 1 ? 1 : workerBudget({ items, perItemMemory: 2 * MAX_FIXED_BYTES, host: HostResources.read() });
/// ```
pub(super) fn lint_workers_for(items: usize) -> usize {
    if items <= 1 {
        return 1;
    }
    let per_item_memory: u64 = (MAX_FIXED_BYTES as u64).saturating_mul(2);
    return worker_budget(&BudgetRequest {
        items,
        per_item_memory,
        ceiling: None,
        cap: None,
        host: &HostResources::read(),
    });
}

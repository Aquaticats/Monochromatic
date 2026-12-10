//! Completes a merge or pull without touching staged work:
//! reads the checkout where it would write and the record of a person's own work,
//! makes the merge and puts it in the checkout,
//! finishes or saves one another command left,
//! and makes the automatic push a landed commit still owes.

pub mod finishing_or_saving_a_merge_another_command_left;
pub mod keeping_every_byte_of_the_persons_own_work_while_the_merge_lands;
pub mod making_the_merge_and_putting_it_in_the_checkout;
pub mod reading_the_checkout_where_a_merge_or_pull_would_write;
pub mod the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes;

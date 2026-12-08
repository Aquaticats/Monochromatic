//! Removes a worktree's ZFS clone: proves the removal safe, destroys the snapshots it verified, finishes or cancels a removal that stopped, takes out a clone the kernel will not release, and settles the records it leaves.

pub mod removing_a_clone_the_kernel_will_not_release;

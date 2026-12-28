# The staging bind and move calls had no removal caller, 2026-12-28T13:25:00-05:00

The program stopped binding the staging folder,
making it private and moving a clone onto it in commit `3913b4685b328a247b086b5f4cbffa545837f27f`,
first released in `monochromatic-git-policy-cli-v0.6.1-alpha.110`,
and has unmounted at the slot since then.
`move_mount` answered `EINVAL` in the old M arms because Linux `do_move_mount` refuses a mount whose parent is shared,
and the current handler leaves the checkout shared so its slot unmount reaches other mount namespaces.
The unused bind,
make-private and move calls,
their contract and test stand-ins,
the move back to the slot,
the M arms module and its ZFS package list lines were therefore removed.
The recovery of a staging folder,
record or claim an older release left stays in `staged_unmount_recovery.rs`,
`staged_unmount_held.rs`,
`staging_cleanup.rs` and the staging claim modules.

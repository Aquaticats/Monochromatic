# What this folder holds

The evidence for
`doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md`,
made by one round on 2026-11-30.
It holds no label,
address or identifier of any machine:
the guest that ran the arms was destroyed before this folder was committed,
and nothing here names it.

## `the-arms-in-the-guest-run-4.txt`

The whole standard output of the probe's last pass,
which is the pass the page's claims rest on.
Every line is one field of one arm,
`arm=<name> <field>=<value>`,
so a reader greps a claim's arm rather than reading the file.
It records a kernel of `7.0.0-28-generic`,
OpenZFS `zfs-2.4.1-1ubuntu5.1` with `zfs-kmod-2.4.1-1ubuntu5`,
a 2 GiB file-backed pool `zkpool` at `/zkpool.img` inside the guest,
and its dataset `zkpool/clone` at `/slot`,
and it ends with `failures=0`,
which counts the arms whose control did not behave as the arm needs.

The pass was:
`sudo python3 /home/ubuntu/holders_probe.py`,
pushed to the guest from this round's scratch folder,
run as root,
in a `systemd-run --user --scope` on this workstation's side with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec` set.

## `the-arms-in-the-guest-run-1-first-pass.txt`

The probe's first pass,
kept because it is the probe's own red:
its session-leader arm passed the mode word in the wrong argument,
so every one of its three arms ran the default and the child died in all of them,
and its lazy-detach arm read the detached copy through a fresh path rather than through the holder's working directory.
The page's session-leader section rests on run 4,
not on this file.

## `the-probe-script-that-ran-in-the-guest.py`

The probe exactly as run 4 pushed it.
Every arm makes its own source folder,
runs a control on the same mount,
starts one holder that reaches the mount through the mount itself,
and asks for the unmount;
`arm_plain` is the shape of the unmount arms,
`arm_exe`,
`arm_stopped`,
`arm_zombie`,
`arm_lazy_bind`,
`arm_zfs_*` and `arm_sighup` are the arms that need something else.
Nothing in it touches a pool of any host:
the pool it makes is a file inside the guest.

## `check-the-quotations.py`

A copy of the checker at
`doc/planning/cli-git-zfs-two-forces-and-the-holders-an-account-cannot-see-evidence/check-the-quotations.py`,
unmodified.
It checks every `<!-- quote-block: path:start-end -->` marker in the page against the lines it cites,
and its last line names how many it checked and how many mismatched.
It printed `quotations checked: 11, mismatched: 0` for the page at the commit that carries it.

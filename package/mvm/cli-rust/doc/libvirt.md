# libvirt commands in the Rust mvm

Unapproved and non-final.
Moved here from the package `README.md` Status section when each provider started naming its own commands;
the words below are unchanged.

## `libvirt exec`

`--backend libvirt exec <name> -- <command…>` is answered here for a Linux machine with a usable `meta.json` record:
the command runs through the QEMU guest agent as today's marked shell command,
the guest's captured standard output and standard error come back apart and its exit status becomes this program's status,
with today's quit sentences for a refused or unconfirmed launch,
a result carrying no marker,
a result too large for libvirt to hand over,
a domain that is gone or has not answered for five minutes,
a missing session daemon and a virsh call stopped at the deadline of its request plus thirty seconds.
The words after `--` reach the guest's shell the way every backend quotes them,
and the call is handed over before libvirt is asked for `--stdin`,
an invalid machine name,
an empty command,
`--verbose`,
`--host`,
another logger level or destination,
a malformed virsh or qemu-img command variable,
a `meta.json` record that cannot be read or does not pass today's checks,
a Windows or ReactOS machine,
or a call when no session daemon answers the daemon question.
Today's logger warning line for a discarded result is not printed;
the failure sentence under it is today's.
A session daemon that leaves between the launch and a status request prints today's session-unavailable sentence here,
where today's program restarts the daemon and repeats the request once.

## `libvirt destroy`

`--backend libvirt destroy <name>` and its hidden `rm` alias are answered here for one named machine:
the same name check,
template refusal,
daemon question,
`virsh destroy`,
`domstate` only after a failed stop,
`undefine --remove-all-storage`,
`list --all --name` only after a failed undefine,
folder and shared-file removal,
backing-link removal,
storage-left refusal and provider-record removal as today's program,
with today's info lines and failure sentences without starting Node.
A stopped destroy can be typed again and finishes the remaining steps.
`--all`,
`--prefix`,
a host alias,
`--verbose`,
another logger destination and a malformed virsh command variable are handed over before libvirt changes anything.

## `libvirt list`

`--backend libvirt list` and its `ls` alias are answered here from one `virsh list --all` call after the daemon question,
with the same words,
environment,
and 120-second listing deadline today's program uses,
and with the machine sizes recorded in each `meta.json`:
the same rows,
prefix filter and count,
failed-command words,
unresponsive words,
and exit status are printed without Node,
including the worktree a provider record names beside its machine,
and the call is handed over when the configured virsh or qemu-img variable is malformed,
when a sweep line waits for this provider,
when a run-owned record of this computer names an owner that ended,
when the provider-record folder or one record is not the plain case,
when the call is verbose,
when the call named a host alias,
when no session daemon answers the daemon question,
or when the daemon leaves between that question and the listing;
today's program starts the daemon in its own user unit in those last two cases.

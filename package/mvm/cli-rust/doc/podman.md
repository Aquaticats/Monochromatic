# Podman commands in the Rust mvm

Unapproved and non-final.
Moved here from the package `README.md` Status section when each provider started naming its own commands;
the words below are unchanged.

## `podman list`

`--backend podman list` and its `ls` alias are answered here from one `podman ps` call with the same words,
environment and sixty-second deadline today's program uses:
the same rows,
prefix filter and count,
failed-command words and exit status are printed without Node,
including the worktree a provider record names beside its machine,
and the call is handed over before Podman starts when a sweep line waits for this provider,
when a run-owned record of this computer names an owner that ended,
when the provider-record folder or one record is not the plain case,
when the call is verbose,
when the call named a host alias,
or when the configured Podman command variable is malformed.
One sentence differs from the TypeScript program:
a Podman listing answer that is not JSON,
on `list` or during a destroy's gone confirmation,
prints `mvm: podman ps printed no JSON: <excerpt>` instead of Node's `JSON.parse` message.

## `podman create`

`--backend podman create <name>` is answered here for the plain image and `--vcpus`/`--memory` when no `chromapm.lock.json` stands above the lock root (or `--image ubuntu-plain`):
the same `podman ps`,
`podman create` with the shared disk-weight options,
and `podman start` calls,
no files left,
the same note on standard error,
and removal of the container when start fails or a signal stops the create.
Images other than the plain one,
a lock file's dev-tools choice,
`--from`,
`--server-type`,
`--delete-after`,
`--end-with-process`,
`--location`,
`--needs-vm`,
`--network`,
`--quota-wait-seconds`,
`--rental`,
`--screen`,
`--disk-gib`,
`--verbose`,
`--host`,
other logging,
a malformed command variable or a sweep's records are handed over whole before Podman runs.
The questions,
lines and cleanup order are in [`doc/what-podman-create-asks-and-leaves.md`](what-podman-create-asks-and-leaves.md).

## `podman destroy`

`--backend podman destroy <name>` and its hidden `rm` alias are answered here for the plain case:
a valid name whose record folder is known and whose command variable parses.
The program refuses an identifier reading and an invalid name in today's words before Podman runs,
removes only the named container with `podman rm --force --time 0` and today's sixty-second deadline,
reads `podman ps --all --format json` until two reads a second apart omit the container or today's two-minute wait bound passes,
and removes the valid Podman provider record under the name as today's wrapper does.
A wait that passes its bound leaves the record,
says the destroy did not confirm the container gone,
and names `mvm --backend podman list` and `mvm --backend podman destroy <name>`;
`MVM_PODMAN_DESTROY_TIMEOUT_MS` overrides that bound.
Both programs use the same bound and sentence.
No volume,
network or folder is removed,
no progress line is printed,
and the exit status and Podman calls match today's program.
Before Podman removes anything,
the call is handed over for `--all`,
an unknown record folder,
`--verbose`,
`--host`,
another logger level or destination,
or a malformed Podman command variable.

## `podman exec`

`--backend podman exec <name> -- <command…>` is answered here for a command without `--stdin` in a valid machine name:
today's program captures the command's streams and prints them only once it ends,
while this program passes its bytes through to standard output and standard error as they arrive,
as the Beam exec does;
the person sees the same bytes for text the two agree on,
and bytes that are not valid UTF-8 reach the caller unchanged.
It runs `podman exec mvm-<name> /bin/sh -c <line>` with today's one word or quoted several words,
as the container's own user and in its own folder,
with an empty standard input,
and exits with the container command's own status;
a container that is gone keeps Podman's own error words and status,
and a command Podman could not start prints today's two-line sentence and exits 1.
Before Podman is asked,
the call is handed over for `--stdin`,
an invalid machine name,
an empty command,
`--verbose`,
`--host`,
another logger level or destination,
or a malformed Podman command variable.

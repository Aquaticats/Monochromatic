# Hyper-V commands in the Rust mvm

Unapproved and non-final.
Moved here from the package `README.md` Status section when each provider started naming its own commands;
the words below are unchanged.

## `hyper-v list`

`--backend hyper-v list` and its `ls` alias are answered here from the hosts file's entries,
each host's notes and one PowerShell state question over the kept SSH connection,
with the same socket name and `ssh` words today's program uses:
the same rows,
owner,
provider and region,
prefix filter and count,
note migration and ended-machine clean-up,
failure words and exit status are printed without Node,
and the call is handed over before any host is asked when the call is verbose,
the provider records need today's program,
the hosts file is damaged in a way this reader does not word,
several hosts offer the backend,
an SSH setting is malformed,
or the socket folder is unusable.

## `hyper-v exec`

`--backend hyper-v exec <name> -- <command…>` is answered here for a machine whose ready note records it:
a Linux machine runs the command through the PowerShell TCP relay and the local guest ssh client,
and a Windows machine runs it through PowerShell Direct,
streaming both streams while the command runs and exiting with the guest command's own status.
A Linux machine refuses `--stdin` in today's words before the guest is asked,
and a Windows machine forwards `--stdin` base64 in the host script.
The program reads the same hosts file,
notes,
machine marker,
PowerShell scripts,
relay and guest ssh words as today's program,
and the same failures keep today's sentences,
including a command lost after it started,
a relay or guest ssh connection that breaks in the middle,
a machine whose VM is off,
a name no ready note records,
and a malformed marker.
The call is handed over whole before any host is asked when the call is verbose,
the command is empty,
the host,
guest ssh or upload command variable is malformed,
the runtime folder is unusable,
no home folder names the Hyper-V data folder,
the provider records or a sweep line need today's program,
the hosts file is damaged in a way this reader does not word,
or several hosts offer the backend.

## `hyper-v destroy`

`--backend hyper-v destroy <name>` and its hidden `rm` alias are answered here for one named machine:
the hosts file's entries for the backend are read,
every offering host's notes are read over the kept SSH connection as the listing reads them,
a note matches only its exact name,
and the machine is ended only when every matched note says its backend is `hyper-v` and its computer is this computer's mark,
by today's destroy script over the host's standard input with its two-minute deadline,
which stops and removes machines by the note's identifier and attempt folder and unregisters the deadline task,
and the note is removed only after the script prints `GONE`,
with today's info line,
failure sentences,
exit status and the same calls in the same order as today's program.
Today's destroy ignores `--host`,
so this program asks every offering host like it.

Before any host is asked the call is handed over whole for `--all`,
`--verbose`,
`--by id`,
another logger level or destination,
a malformed SSH setting,
unusable socket folder or a hosts file damaged in a way this reader does not word.
When a matched note names another backend or another computer,
the call is handed over before any command that changes anything goes out.

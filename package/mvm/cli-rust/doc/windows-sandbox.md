# Windows Sandbox commands in the Rust mvm

Unapproved and non-final.
Moved here from the package `README.md` Status section when each provider started naming its own commands;
the words below are unchanged.

## `windows-sandbox destroy`

`--backend windows-sandbox destroy <name>` and its hidden `rm` alias are answered here for one named machine:
the hosts file must offer the backend on exactly one host,
that host's notes are read over the kept SSH connection as the listing reads them,
a note matches only its exact name and the `windows-sandbox` backend,
and the sandbox is ended through the listing's own scheduled task code:
its maker task ends,
every task in its attempt folder ends,
the sandbox is stopped when it is open and listed again,
the attempt folder is removed,
and the note is removed only after the host printed `FOLDER_GONE`,
with today's failure sentences,
exit status and the same calls in the same order as today's program,
printing nothing on success.
Today's destroy ignores `--host` and reaches no host when several offer the backend.

Before any host is asked the call is handed over whole for `--all`,
`--verbose`,
`--by id` or another reading than `name`,
another logger level or destination,
a malformed SSH setting,
unusable socket folder or a hosts file damaged in a way this reader does not word.
When a matched note names another computer,
the call is handed over before any command that changes anything goes out.

## `windows-sandbox list`

`--backend windows-sandbox list` and its `ls` alias are answered here from the hosts file's entries,
the host's notes and one PowerShell question for the open sandboxes over the kept SSH connection,
with the same socket name and `ssh` words today's program uses:
the same rows,
owner,
provider and region,
prefix filter and count,
note migration,
failure words and exit status are printed without Node,
and the call is handed over before any host is asked when the call is verbose,
the provider records need today's program,
the hosts file is damaged in a way this reader does not word,
several hosts offer the backend,
an SSH setting is malformed,
or the socket folder is unusable.

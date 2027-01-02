# UTM commands in the Rust mvm

Unapproved and non-final.
Moved here from the package `README.md` Status section when each provider started naming its own commands;
the words below are unchanged.

## `utm list`

`--backend utm list` and its `ls` alias are answered here from the hosts file's entries,
the Mac's notes,
its starter process records and UTM's own machine list over the kept SSH connection,
with the same socket name and `ssh` words today's program uses:
the same rows,
owner,
provider and region,
prefix filter and count,
note migration,
ended-machine clean-up and old key folder sweep,
failure words and exit status are printed without Node,
and the call is handed over before any host is asked when the call is verbose,
the provider records need today's program,
the hosts file is damaged in a way this reader does not word,
several hosts offer the backend,
an SSH or `utmctl` setting is malformed,
or the socket folder is unusable.

## `utm destroy`

`--backend utm destroy <name>` and its hidden `rm` alias are answered here for one named Linux machine:
the hosts file's entries for the backend are read,
the one Mac's notes are read over the kept SSH connection as the listing reads them,
a note matches only its exact name,
the machine is ended by the note's identifier and attempt folder,
stopped only when UTM lists it under a status other than `stopped`,
deleted through `utmctl`,
its attempt folder and launch agents removed,
proved gone by UTM's list and the folder question,
its local key folder removed only then,
and its note removed only after that,
with today's failure sentences,
exit status and the same calls in the same order as today's program.
The base a machine was copied from is not touched.

Before any host is asked the call is handed over whole for `--all`,
`--verbose`,
`--by id` or `--by run-name`,
several hosts offering the backend,
a malformed SSH or `utmctl` setting,
an unusable socket folder,
or a hosts file damaged in a way this reader does not word.
When the matched note names a macOS or Windows starter machine,
the call is handed over after the notes read and before any changing command goes out.

## `utm exec`

`--backend utm exec <name> -- <command…>` is answered here for a Linux guest of the one Mac offering the backend:
the hosts file's host is chosen,
the Mac's note naming the machine is read,
UTM's `ip-address` question names the guest address,
and one `ssh` call through the Mac's alias with the machine's key runs the words as today's line,
its captured standard output,
standard error and exit status printed apart and unchanged,
with today's failure words when no note matches the name,
the note has no identifier,
or the Mac's kept connection breaks.
The call is handed over whole before the host is asked for `--stdin`,
an empty command,
`--verbose`,
another logger level or destination,
a malformed `MVM_HOST_SSH_COMMAND`,
`MVM_UTMCTL_COMMAND` or `MVM_UTM_SSH_COMMAND`,
several hosts offering the backend,
or an unusable socket folder;
and before the guest is asked for a macOS or Windows starter note,
or a guest UTM reports no address for.
`--host` is ignored on exec as today's program ignores it.

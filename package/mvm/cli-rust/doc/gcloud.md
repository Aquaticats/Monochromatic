# Google Cloud commands in the Rust mvm

Unapproved and non-final.
Moved here from the package `README.md` Status section when each provider started naming its own commands;
the words below are unchanged.

## `gcloud sizes`

`--backend gcloud sizes` is answered here from the kept zone list,
machine types and dated price list:
the same files today's program reads,
with today's lines and status,
including a call with no named zones or with a region in `--location` or `MVM_GCLOUD_ZONES` while the kept zone list is fresh,
and the whole call is handed over when any file is missing,
unreadable,
of another shape,
from the future or older than today's program accepts.
No request to Google is written here.

## `gcloud exec`

`--backend gcloud exec <name> -- <command…>` is answered here when a kept SSH connection to the machine already stands:
the socket's path is named from what stands on this computer,
exactly as today's program names it,
the connection is asked to run `true`,
and the command then travels the same socket with today's kept-only OpenSSH words,
this crate's quoting,
captured streams,
exit status and one-hour deadline sentence.
No Google request is made and no program other than `ssh` is started.
When no kept connection stands,
when the probe finds it dead,
when it refuses another session,
or for `--stdin`,
`--verbose`,
`--host`,
`MONOCHROMATIC_VERBOSE`,
an invalid name,
an empty command,
a malformed ssh command variable,
a malformed `MVM_GCLOUD_NETWORK` route or an unusable socket folder,
the whole call is handed over to today's program,
which opens the connection and answers.
Starting the connection,
replacing a dead one,
its waiting and retries through the tunnel,
and its fallback through `gcloud compute ssh` stay today's program's.

## `gcloud list`

`--backend gcloud list` and its `ls` alias are answered here from Compute Engine's HTTPS API,
with the sign-in read from gcloud's configuration files and token command,
the ordered zones,
when no zones are named one aggregated instances request for every project zone (two calls and one kept connection instead of one call per zone) and otherwise the paginated instances per zone,
and the machine types the rows name:
the same rows,
sizes,
gone times,
prefix filter and count,
record and request failure words,
masking of the project and every token,
and exit status are printed without Node,
through the TLS client of rustls with the embedded public roots.
The call is handed over before any request when a sweep line waits,
when a run-owned record of this computer names an owner that ended,
when the Google Cloud gone-run sweep is due,
when the call is verbose,
when the call named a host alias,
when `MVM_GCLOUD_COMMAND` names a stand-in command,
when gcloud's configuration carries an auth setting or cannot be read,
or when the configured project or sign-in cannot be read.

With `MVM_SERVER=1`,
`--backend gcloud list` goes through the account's `mvm` server:
the first call starts it,
the second call finds that same server and opens no new provider connection,
and its output,
standard error and exit status are byte for byte those of the answer without a server.
The client hands over its words,
environment,
working folder and open output and error.
The server sends its `ready` word and runs nothing before the client's word to go.
A client that leaves after `ready` leaves the server running nothing,
and a client that is stopped holds its place of the server for the server's handshake bound at most.
Once the client has sent its `go` word and that write succeeded,
it waits for the server's answer as long as the server lives and never runs the command itself;
a write of `go` that fails means nothing ran,
and the client answers locally within its wait bound as before.
Where the server does not send `ready` or hands the command over,
the client answers locally as before.
When the server ends after the client's `go` word,
the client prints one sentence saying whether the command finished is not known and to run `mvm list`,
and ends with a nonzero status.
A Ctrl-C at the client ends the client at once,
while the server keeps running the command it took.
The server ends after three hours idle and gives way to a newer build.
`MVM_TEST_SERVER_IDLE_MS` and `MVM_TEST_SERVER_BUILD_ID` shorten the idle time and name the build for tests,
and `MVM_TEST_SERVER_WAIT_MS` shortens the client's wait for the server's first word.
Nothing is switched on for a person who types `mvm` today.

## `gcloud destroy`

`--backend gcloud destroy <name>` and its hidden `rm` alias are answered here for the plain case:
a valid name whose machine carries mvm's ownership label and is not a run-commit machine,
with no host folder under the vms directory and no kept SSH connection socket.
The program refuses an identifier reading and an invalid name in today's words before any request,
lists the instances,
sends one instance delete per matching zone over HTTPS with one request id,
waits for each operation by its name,
reads the instance and disk listings until two reads in a row find the machine and its boot disk gone,
and removes the valid gcloud provider record under the name as today's wrapper does.
A delete that got no answer is asked again only where today's program asks it again,
with the same request id and growing pauses,
and a repeat that answers not found counts as done;
a refused delete is not asked again.
A machine whose name begins the same way,
and a machine named exactly so without mvm's ownership label,
get no changing request.
The info lines,
refusal words,
exit status,
requests and provider records match today's program,
except the moment inside each info line,
which each program reads from its own clock,
and the request id,
which each program makes random.
Before the first changing request,
the call is handed over whole for `--all`,
`--by`,
`--verbose`,
`--host`,
another logger level or destination,
a kept run-commit template disk,
a run-commit machine,
a standing host folder,
a kept connection socket,
a stand-in gcloud command,
gcloud's auth setting,
an unreadable configuration or project,
and a project id or sign-in this program cannot read.

## `gcloud remove-template`

`--backend gcloud remove-template <name>` is answered here for the plain case:
a valid name whose labelled template disk no machine attaches,
with no other expired kept disk awaiting today's background sweep.
The program refuses an invalid name in today's words before any request,
lists the disks and machines,
holds the run-commit lock of a leftover disk's run while it deletes,
sends one disk delete per matching disk over HTTPS with one request id,
waits for each operation by its name,
reads the disk listing until two reads in a row omit the disk,
and prints today's removal line per disk.
A disk a machine attaches,
a disk another data folder left whose live run holds no lock,
and a name two zones hold all keep today's answers:
the first is refused,
the other two are removed.
A delete that got no answer is asked again only where today's program asks it again,
with the same request id and growing pauses,
and a repeat that answers not found counts as done;
a refused delete is not asked again.
The info lines,
refusal words,
exit status and requests match today's program,
except the moment inside each info line,
which each program reads from its own clock,
and the request id,
which each program makes random.
Before the first changing request,
the call is handed over whole for `--verbose`,
`--host`,
another logger level or destination,
an expired kept disk another template awaits the background sweep for,
a stand-in gcloud command,
gcloud's auth setting,
an unreadable configuration or project,
and a project id or sign-in this program cannot read.

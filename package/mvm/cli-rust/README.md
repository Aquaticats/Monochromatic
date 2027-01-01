# monochromatic-mvm

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

## Status

Unapproved and non-final.
**Written by Claude** on 2026-12-31.
The `gcloud exec` kept-connection answer was written by Claude on 2027-01-01;
no owner acceptance is quoted.
This is part of step 2 of [`doc/planning/mvm-in-rust.md`](../../../doc/planning/mvm-in-rust.md):
the program defines every command of `mvm` with `clap`
and answers `mvm --help` and `mvm <command> --help` from those declarations without starting Node.
Its help takes `clap`'s layout with today's words,
as the owner chose on 2026-12-31.
A wrong call clap can refuse is refused with clap's own message on standard error,
with exit status 1 and nothing on standard output,
without starting Node.
A missing,
retired or unknown backend word keeps today's sentence.

### `scan-a-branch`

`scan-a-branch` is answered here when a listing file is handed with `--live-listing`:
its own strict parser,
its Git reads and its findings and counts print today's words and exit with today's statuses,
without starting Node.
Without a listing file the command still hands the call over,
because only today's TypeScript asks the providers which machines exist now.

### `spot-providers`

`spot-providers` is answered here from the spot-machine log:
its folder and `MVM_SPOT_MACHINE_LOG_DIR` override,
its JSON line shape,
torn and unknown lines skipped,
both log files read in today's order,
and today's verdict,
counts and naughty window printed.
`MVM_TEST_CLOCK_MS` fixes the moment a test judges the log at.
TypeScript stays the log's only writer.

### `gcloud sizes`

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

### `beam sizes`

`--backend beam sizes` is answered here from the kept Beam dated price list in the same folder,
with today's lines and status,
and the whole call is handed over when that file is missing,
unreadable or older than a day;
a disk size,
named server type or location is refused in today's words without Node.
No request to Beam is written here.

### `beam create`

`--backend beam create <name>` is answered here for the plain case:
no `--image` other than the plain one (absent,
`ubuntu` or `ubuntu-plain`),
no `--from`,
`--screen`,
`--needs-vm`,
`--end-with-process`,
`--network`,
`--location` or `--server-type`,
no `chromapm.lock.json` found for the dev-tools recipe (a kept template or bake is today's work),
a valid Beam name,
a fresh kept Beam price list,
plain logging and no sweep line or ended run-owned record waiting.
The program asks Beam for the template listing,
sweeps expired dev-tools templates and may boot a fresh one when no recipe lock is found,
then asks `beam vm new` on Beam's spot,
shared and performance tiers with today's words and deadlines,
waits for room on the account processor quota,
and removes any machine a failed or interrupted create left before ending with the signal that stopped it.
`--disk-gib` and `--delete-after` are refused in today's words before Beam is asked.
In this repository a plain create is always handed whole to today's TypeScript program,
because a `chromapm.lock.json` stands at the repository root and the search climbs from wherever you type the command.

A missing or stale price list (whose refresh talks to Beam's website),
an image other than the plain one,
a graphics card or other need,
a clone,
a process-owned record,
a host alias or named size,
an invalid name and another logger level or destination are handed over whole before anything is asked.

### `beam list`

`--backend beam list` and its `ls` alias are answered here from one `beam vm list` call with the same words,
environment and sixty-second deadline today's program uses:
the same rows,
prefix filter and count,
error words,
masking of identifiers and addresses,
and exit status are printed without Node,
including the worktree a provider record names beside its machine,
and the call is handed over before Beam starts when a sweep line waits for this provider,
when a run-owned record of this computer names an owner that ended,
when the provider-record folder or one record is not the plain case,
when the call is verbose,
when the call named a host alias,
or when the configured Beam command variable is malformed.

### `beam leftovers`

`--backend beam leftovers` is answered here from one `beam vm list` call,
the host's `vms` folders and one `beam vm template list` call:
today's machine-folder,
stored dev-tools template and run-commit template lines,
ages,
expiry note,
failure words and exit status print without Node,
and nothing is removed.
It is handed over before Beam starts for `--verbose`,
`--host`,
a malformed Beam command variable,
or when the provider records need today's sweep.

### `beam remove-template`

`--backend beam remove-template <name>` is answered here for a valid template name whose name is not refused as an mvm dev-tools template,
whose listing checks find a kept template,
a machine using the template or standing under the typed name,
and whose removal answers within today's five-minute deadline and leaves the template unlisted.
The program asks Beam for its machine and template listings,
removes with `beam vm template rm`,
asks again that the template went,
and prints today's info lines,
refusal words and exit status,
and an invalid template name is refused in today's words before Beam is asked.
Before Beam is asked,
the call is handed over for `--verbose`,
`--host`,
another logger level or destination,
or a malformed Beam command variable.

### `beam destroy`

`--backend beam destroy <name>` and its hidden `rm` alias are answered here for the plain case:
a valid name with no host folder under the vms directory,
whose listing answer is complete and whose delete answers within today's two-minute deadline.
The program lists Beam once,
asks for the templates when no machine matches,
deletes with `beam vm rm` when one does,
reads the listing until two reads in a row omit the machine,
and removes the valid Beam provider record that stands under the name as today's wrapper does.
The info lines,
refusal words,
exit status and calls to Beam match today's program,
except the moment inside each info line,
which each program reads from its own clock.
Before anything changes at Beam or in a record,
the call is handed over for `--all`,
`--by`,
a name invalid for Beam or for the provider-record path,
an existing host folder,
`--verbose`,
`--host`,
another logger level or destination,
or a malformed Beam command variable.

### `beam exec`

`--backend beam exec <name> -- <command…>` is answered here for a command without `--stdin` in a valid Beam machine,
whose name fits today's rule:
Beam's streaming `vm exec` runs the command inside the guest through its shell,
its bytes pass to standard output and standard error as they arrive,
and the program exits with the guest command's status.
The guest script carries the end marker that keeps a command printing Beam's client-gone words apart from the client itself;
when the marker arrives the command's own output is not judged,
and only without it is standard error checked for Beam's output-too-large refusal.
Each stream keeps only a bounded tail in memory,
and bytes held back while a possible refusal awaits the marker print when the marker arrives;
once more than that bound is held,
the text is the command's own and is printed from then on.
A slow reader of standard output or error gets every byte while a reader still writes,
and the pipe wait ends only while a reader has waited on Beam's pipe past its bound.
A failed standard-output write other than a closed reader ends Beam,
names its reason in one line and exits 1.
A gone machine ends with today's status and sentence after one listing call,
an output larger than Beam passes on prints today's masked sentence,
a command stopped at the deadline prints today's sentence,
and a gone standard-output reader ends Beam and exits 1.
Before Beam is asked,
the call is handed over for `--stdin`,
an invalid name,
an empty command,
`--verbose`,
`--host`,
another logger level or destination,
or a malformed Beam command variable.

### `podman list`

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

### `podman create`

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
lines and cleanup order are in [`doc/what-podman-create-asks-and-leaves.md`](doc/what-podman-create-asks-and-leaves.md).

### `podman destroy`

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

### `podman exec`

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

### `libvirt exec`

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

### `gcloud exec`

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

### `libvirt destroy`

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

### `libvirt list`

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

### `hyper-v list`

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

### `hyper-v exec`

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

### `hyper-v destroy`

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

### `windows-sandbox destroy`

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

### `windows-sandbox list`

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

### `utm list`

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

### `utm destroy`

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

### `utm exec`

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

### `gcloud list`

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

### `aws list`

`--backend aws list` and its `ls` alias are answered here from Amazon EC2's signed HTTPS reads,
with the role credentials read from the AWS CLI's cached Identity Center role-credentials file and kept in memory for one listing,
the enabled regions,
the standing machines asked side by side up to today's line of twenty-four requests,
every page followed and the local records read for memory and worktrees:
the same rows,
states,
sizes,
zone names,
gone times,
duplicate-name identifiers,
prefix filter and count,
record and request failure words,
masking of account numbers,
ARNs,
access key ids and tokens,
and exit status are printed without Node,
signed with HMAC-SHA256 and SHA-256 through the TLS client of rustls.
The call is handed over before any request when a sweep line waits,
when a run-owned record of this computer names an owner that ended,
when the call is verbose,
when the call named a host alias,
when `MVM_AWS_COMMAND` names a stand-in command,
when the local API address is not today's loopback root,
when the profile is not a plain Identity Center profile,
when the cached role credentials are missing or within botocore's fifteen-minute renewal window,
when a local machine record cannot be read plainly,
or when the sign-in would need a token,
a browser or a store write.

### `aws destroy`

`--backend aws destroy <name>` and its hidden `rm` alias are answered here for the plain case from Amazon EC2's signed HTTPS requests,
the schedule and launch-template removals,
and today's local record and host-folder removals.
The program reads the machine record for the region to ask first and the schedule name it carries,
finds the named machine by `DescribeInstances` filters for `mvm=true`,
its standing states and the exact `Name` tag,
terminates it with `TerminateInstances`,
and waits by polling `DescribeInstances` by instance id until Amazon says it is terminated or the deadline passes.
It removes the record's schedule with `DeleteSchedule` carrying one client token,
lists schedules with a signed GET with no body and left launch templates with direct signed requests,
falling back to the `aws` command where today's program falls back,
refuses a region that did not answer,
removes the AWS machine record and the provider record,
removes the leftover host folder with its shared-file line,
refuses a folder holding a local machine's records,
sends today's info and warning lines,
and exits with today's status without starting Node.
A change is sent again only where today's program sends it again:
a retryable 5xx refusal or lost answer for a read or safe change,
and up to ten tries for an unreadable accepted answer.
The call is handed over whole before any changing request when it is `--all`,
when it is verbose,
when it named a host alias,
when another logger level or destination is set,
when `MVM_AWS_COMMAND` names a stand-in command,
when the local API address is not today's loopback root,
when the profile is not a plain Identity Center profile,
when the cached role credentials are missing or within botocore's fifteen-minute renewal window,
when the machine record is not JSON or the host folder cannot be probed,
when the name reads `--by id` (refused in today's sentence),
or when the name breaks today's name rules (refused in today's sentence).

### `gcloud destroy`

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

### `gcloud remove-template`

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

### auto exec

`--backend auto exec <name> -- <command…>` is answered here when this computer's record of the name is a plain `ready` record whose provider has an exec answer here:
the call goes to that provider's own answer,
after setting a Google Cloud record's project and zone as today's chain does.
A record naming a host is handed over,
as are no record,
a `creating` or `refused` record,
a provider whose exec stays in today's program,
or any other form.
A create that makes a machine on a host computer writes a record naming that host,
so such a Hyper-V or UTM machine is handed over;
a record naming no host,
like one today's program writes when it adopts a listed machine,
is answered here for those two as well.

### Every other call

Every other call is handed over to today's TypeScript program unchanged.
The reading of the provider records stands in its own module for other commands to use,
and the listing's record checks stand in one module both listings call.
The reading of a kept zone list,
a kept machine-types list and a dated price list stand in their own modules for other backends to use.

Checked by its own Rust tests in `package/mvm/cli-rust` on a rented machine,
including a test that compares every command name,
option,
value name,
allowed value,
default and sentence with today's parser,
and by `//package/mvm/cli:test.unit` with `MVM_PROGRAM_UNDER_TEST` naming the built program.
Open:
the fallback that takes Node from `/proc/<parent>/exe` is Linux only,
and every system other than Unix is refused.

## What it does

`mvm --help` and `mvm <command> --help` print clap's help pages from the declarations in `src/`,
without looking for Node or the checkout's script.
A wrong call is refused by clap with its own message naming the option,
the value,
its choices or range,
the usage and a suggestion,
except a missing,
retired or unknown backend word,
which keeps today's sentence.
The hidden worker words and a `scan-a-branch` call with no `--live-listing` file are handed over.
The commands this program answers itself stand under "Status",
each under its own heading.
Every other call replaces itself with Node running `package/mvm/cli/src/cli.ts` in the checkout that holds it,
including a call whose words after `--` belong to the machine's command.

On Unix the hand-over is `execve`:
the process number stays the same,
so arguments pass unchanged,
including ones that are not UTF-8,
empty ones,
and very long ones,
standard input,
output and error,
the working folder,
the environment,
the exit status,
and signals such as Ctrl-C,
all pass through unchanged,
and one Ctrl-C reaches today's program once.

On a system that is not Unix,
it refuses with one message that names the reason and what to run instead.

## How it finds the two pieces

Today's program is found from the checkout that built this executable:
`mvm` walks up from its own executable path,
and takes the first folder holding `package/mvm/cli/src/cli.ts`.
It does not depend on the caller's working folder.

Node is found the way `mvm` finds it today:
the word `node` on `PATH`,
as the pnpm shim and the `#!/usr/bin/env node` line of `src/cli.ts` look it up.
When `PATH` holds no `node`,
it uses the executable of the process that started this wrapper when that executable is named `node`,
without changing `PATH` for today's program;
a Node test runner that strips `PATH` starts this way.

Each failure is one message on standard error,
with status `1` and nothing on standard output:

- no checkout program:
  the message names `package/mvm/cli/src/cli.ts`,
  the executable searched from,
  and the build command `pants --no-pantsd export-codegen //package/mvm/cli-rust:build`.
- no Node:
  the message names `node` on `PATH`,
  the `PATH` value searched,
  the parent check,
  and either putting Node on `PATH` or running `node <program>` directly.

## Use

```sh
# package/mvm/cli-rust/README.md
# from the repository root
pants --no-pantsd export-codegen //package/mvm/cli-rust:build
./package/mvm/cli-rust/target/release/mvm --help
```

Run the mvm suite through it:

```sh
# package/mvm/cli-rust/README.md
MVM_PROGRAM_UNDER_TEST="$PWD/package/mvm/cli-rust/target/release/mvm" pants --no-pantsd export-codegen //package/mvm/cli:test.unit
```

Its speed tests compare a call it hands over (`mvm scan-a-branch --bogus`,
which the branch scan's own parser refuses),
`mvm spot-providers`,
`mvm --backend gcloud sizes`,
`mvm --backend beam sizes`,
`mvm --backend beam list`,
`mvm --backend beam leftovers`,
`mvm --backend beam destroy` over the Beam stand-in,
`mvm --backend beam remove-template` over the Beam stand-in,
`mvm --backend beam exec` over the Beam stand-in,
and `mvm --backend podman list`,
`mvm --backend libvirt list`,
`mvm --backend libvirt destroy`,
`mvm --backend libvirt exec`,
`mvm --backend hyper-v list`,
`mvm --backend hyper-v exec`,
`mvm --backend utm list`,
`mvm --backend utm destroy`,
`mvm --backend utm exec`
and `mvm --backend aws list`
and `mvm --backend aws destroy`
and `mvm --backend auto exec` with the same calls to `node package/mvm/cli/src/cli.ts` directly,
in turns,
and hold the program to at most `1.25` times the direct program's time.

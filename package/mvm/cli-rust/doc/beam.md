# Beam commands in the Rust mvm

Unapproved and non-final.
Moved here from the package `README.md` Status section when each provider started naming its own commands;
the words below are unchanged.

## `beam sizes`

`--backend beam sizes` is answered here from the kept Beam dated price list in the same folder,
with today's lines and status,
and the whole call is handed over when that file is missing,
unreadable or older than a day;
a disk size,
named server type or location is refused in today's words without Node.
No request to Beam is written here.

## `beam create`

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

## `beam list`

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

## `beam leftovers`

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

## `beam remove-template`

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

## `beam destroy`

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

## `beam exec`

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

# Running commands

`mvm exec` and `mvm run` start the command through the QEMU guest agent and wait for it.

## One word is the whole line; several words are words

Exactly one word after `--` is the whole line the guest's shell reads:
`bash -c '<that word>'` on a Linux guest,
PowerShell's `-Command` on a Windows guest,
and the remote login shell over ssh on Hetzner and OVHcloud.
That word is handed over unchanged,
so its pipes,
lists,
redirections and quoting are the guest shell's own syntax:

```sh
# package/mvm/cli/doc/running-commands-in-a-machine.md
# One word: the guest reads the whole line, and runs both commands inside it.
mvm --backend libvirt exec dev-01 -- 'grep MemTotal /proc/meminfo; nproc'
```

Several words are that command's words:
each is quoted for the guest's POSIX shell,
so the guest reads each back as the one word the caller gave.

```sh
# package/mvm/cli/doc/running-commands-in-a-machine.md
# Three words: "sh", "-c", and the line "sh -c" runs.
# What the guest reads: 'sh' '-c' 'grep MemTotal /proc/meminfo; nproc'
mvm --backend libvirt exec dev-01 -- sh -c 'grep MemTotal /proc/meminfo; nproc'
```

Until 2026-12-02 the words were joined with single spaces,
and the join was handed over as the line the guest read,
so the second example above reached the guest as `sh -c grep`,
with `nproc` after it as a command of its own,
and a quoted word of several words lost its quotes.
On 2026-12-01 a round's call of that shape reached the guest as `bash -c bash`,
with `bash script.sh a b` and `cat log` as its arguments,
so the named script never ran,
and the plain `bash` left behind read an input that never ended (issue 6861).
Something handed to `--` as one word keeps its whole-line meaning,
which is the form every note and brief uses;
a command of several words is quoted for the guest by mvm and not by the caller.

A Windows guest keeps the join:
every word is joined with single spaces,
because PowerShell parses the whole `-Command` text itself,
and a word of several words must be quoted for PowerShell by the caller.

`mvm run` builds its line from its own words after `--` the same way,
so the two commands read a command of several words alike.
A command with no `;`,
`|`,
`&&` or quoting of its own reads the same either way,
which is why `mvm --backend libvirt exec dev-01 -- uname -a` needs no second thought.

- Every command first prints a marker line that mvm removes from the output.
  The guest agent finds a finished command by process ID alone,
  and a reused process ID once returned an earlier command's output with exit status 0;
  only a result carrying the marker is returned.
  When no result carries it,
  mvm fails and shows the results it discarded.
  PowerShell parses a whole command before running any of it,
  so a PowerShell command that does not parse prints no marker and is reported this way,
  with the parser's message in the discarded output.
- A status request that the guest agent does not answer is asked again.
  mvm gives up when the domain is gone or when requests stay unanswered for five minutes.
- A command a signal ended reports exit status 128 plus the signal number.
- On a systemd guest a command runs as a child of the guest agent,
  in the agent's unit `qemu-guest-agent.service`,
  so a guest out-of-memory kill ends the agent and the command with it,
  and every command started before that loses its result:
  the agent holds every started command's process ID and captured output in memory only,
  and `guest-exec-status` answers that the process ID does not exist.
  [The troubleshooting record](../../../../doc/troubleshooting/mvm-guest-agent-forgets-a-long-commands-result.md)
  gives the cause,
  the source lines,
  the readings,
  and what the setting cannot do.
  mvm's systemd Linux guests carry `/etc/systemd/system/qemu-guest-agent.service.d/mvm-command-oom.conf`,
  which sets `OOMPolicy=continue`:
  the kernel's kill ends the one process and not the agent,
  the command keeps its own result,
  and a command a signal ended reports 128 plus the signal number.
  The file is written when an image's template is baked,
  so a template baked by an earlier mvm keeps the default
  until a newer dated template is baked with `mvm update`,
  which new guests use,
  or an old template file is deleted once no running guest's disk is backed by it.
- One result may hold about 3 MiB of standard output and standard error together,
  because libvirt hands over at most 4194304 characters per answer.
  A command with more output fails with an error saying so,
  and its output and exit status are lost;
  redirect large output to a file in the guest and fetch it with `mvm pull`.
- On a Windows guest the command runs in PowerShell,
  which reports status 1 when the last program it ran failed,
  whatever that program's own status was.
  End the command with `; exit $LASTEXITCODE` to get the program's status.
- `mvm create` returns once the new VM's guest agent answers,
  and waits up to five minutes for that.
  After a reboot inside the guest,
  a command fails until the agent answers again;
  repeat it.

## The command's standard input is at its end

The guest's command is given a standard input that is already at its end,
so a command that reads its input returns at once with nothing to read.
`cat` and `wc` and a plain `bash` with no script all end there.

`--stdin` hands the command this process's own standard input instead,
so one call can carry the text a command reads:

```sh
# package/mvm/cli/doc/running-commands-in-a-machine.md
# The guest's "wc --lines" reads this call's standard input, which is notes.txt.
mvm --backend ovh exec --stdin dev-01 -- wc --lines < notes.txt
```

Until 2026-12-02 the guest's command read an input that never ended:
ssh's own standard input was a pipe this process never wrote to and never closed,
so a command that read its input waited for input that never came.
A round's call of that shape against a rented machine stood 13,474 seconds,
until its session ended the `ssh` by process number (issue 6861).

`--stdin` is ssh only:
this package starts every libvirt guest's command through the QEMU guest agent,
which passes the command no input this host could write to,
so `--stdin` on that backend is refused with a sentence saying so,
and nothing runs.
To give a libvirt guest's command text to read,
write it into the guest with `mvm push` or into its shared folder and read that path.

## An interrupted run destroys its machine and ends

`mvm run` makes one throwaway machine,
runs one command in it,
and destroys it again.
A Ctrl+C (`SIGINT`) or a manager's stop (`SIGTERM`) during that command
destroys the machine once and ends the process the way the signal asks:
the shell or the manager reports an interrupted program,
with exit status 130 for `SIGINT` and 143 for `SIGTERM`,
rather than a failure of its own.

```text
# package/mvm/cli/doc/running-commands-in-a-machine.md
# What an interrupted run prints, on standard error. The last line is the
# terminal's own echo of the key, not mvm's.
[info] [2026-11-30T14:36:37.918Z] [mvm] [ephemeralRun] ephemeral VM: ephemeral-<eight hex digits> (fresh)
[info] [2026-11-30T14:36:37.967Z] [mvm] [ephemeralRun] received SIGINT, cleaning up...
[info] [2026-11-30T14:36:37.967Z] [mvm] [ephemeralRun] destroying ephemeral VM ephemeral-<eight hex digits>
^C
```

The three timestamped lines are a capture from a run of the stand-in child,
which the cases in `src/backend/ephemeral-run.unit.test.ts` start,
with stand-in operations in place of a backend's,
from `src/backend/fixture.ephemeral-run-interrupted-child.ts`;
the machine's name and the clock are that run's own.
The run's name is written `ephemeral-<eight hex digits>` here,
a placeholder standing for the name that run generated,
and it is the only edit made to the capture this page quotes.
The standard output of `mvm run`,
`mvm exec` and `mvm run-commit` is the guest command's alone:
mvm's own lines go to standard error there,
unless `MONOCHROMATIC_LOG_CONSOLE` names another place.
Every other command logs to standard output.

A second Ctrl+C ends the process at once,
instead of waiting for the destroy already asked for,
which is what asking twice means;
a destroy still in flight can then miss the provider,
and `mvm list` followed by `mvm destroy <name>` removes a machine left behind.

## A run whose destroy could not confirm the machine gone says so and ends nonzero

`mvm run` destroys its machine again before it answers,
and a destroy returns only once it has seen the machine gone.
When the destroy fails,
the machine may still stand,
and a rented machine that stands still bills,
so the run says so on standard error and does not end with the success of the command it ran.

```text
# package/mvm/cli/doc/running-commands-in-a-machine.md
# What a run whose destroy could not confirm prints on standard error, the wording
# of the sentence in src/machine-may-still-stand.ts, with the label and the
# backend of the example the OVHcloud section runs.
mvm: the destroy of mvm-ephemeral-example did not confirm it gone, so the machine may still stand, and still bill if it was rented; run `mvm --backend ovh list` to see the machines this backend holds, and `mvm --backend ovh destroy ephemeral-example` to end it
```

The sentence names the machine's label as the provider knows it,
the command that lists the machines the backend holds,
and the command that ends this one,
because those three are what a person acts with.
What the destroy itself answered stays in the log record the run writes when the destroy fails,
which goes to standard error with every other log record of a run.

A run whose destroy could not confirm the machine gone ends with `3` when the command it ran succeeded.
No other status of a one-shot run means that:
`0` is a run whose machine is gone,
`1` is `mvm` reporting a failure of its own,
`130` for `SIGINT` and `143` for `SIGTERM` are a run a signal ended,
and every other status is the command's own.
So a script can tell a machine that may still stand from both success and mvm's own failure,
and can act on it with the two commands the sentence names.

When the command itself failed,
the run keeps the command's own status and prints the sentence anyway.
A caller reads that status as the work it asked for failing,
and the sentence on standard error is what says a machine may stand beside it.
A command that itself exits `3` therefore ends its run the same way a machine that may still stand does,
so the status alone does not settle which of the two a run met:
the sentence on standard error is what does.

## A machine made for one command has an end

`run` and `run-commit` destroy their machine when the command ends.
A maker that dies without its teardown
(`SIGKILL`,
a service manager's stop that does not wait long enough,
the out-of-memory killer,
a power loss) leaves the machine to whatever the provider does by itself.

- **Google Cloud** (`gcloud`,
   and `auto` when it takes Google Cloud):
   every machine `run` and `run-commit` make carries `--max-run-duration=24h`
   with `--instance-termination-action=DELETE`,
   so Google Cloud deletes it a day after it starts,
   and `list` shows `gone at <time>`.
   `MVM_GCLOUD_ONE_COMMAND_DELETE_AFTER` names another end,
   as the duration Google Cloud's flag takes:
   `3d` for a job longer than a day,
   `30m` for one its caller bounds.
   Compute Engine cannot move the end of a running machine
   (`gcloud compute instances set-scheduling` is for a stopped one),
   so the end is set once and far off:
   mvm itself ends a command after one hour,
   jobs of two hours are ordinary here,
   and a forgotten machine of the default size in Montreal costs at most about
   0.71 USD on spot and 4.05 USD on standard until then
   (rates read on 2026-12-19).
   The day is counted from when the machine starts running,
   so a wait for quota before it takes nothing from it.
   A `run`'s boot disk goes with its machine.
   A `run-commit`'s disk stays,
   and bills as a disk,
   as the worktree's template or as a leftover that the next run of the worktree
   or `remove-template` removes.
   On 2026-12-25 an `e2-micro` spot machine that a `run-commit` with
   `MVM_GCLOUD_ONE_COMMAND_DELETE_AFTER=8m` made was left by killing `mvm` while its command ran:
   Google Cloud deleted it eight minutes after it started
   (`compute.instances.deferredDelete`),
   and its disk stayed.
- **Beam machines** (`beam`):
   every create carries `--ttl` 900 with `--idle-action pause`
   (see [The Beam backend](the-beam-backend.md)),
   so an abandoned machine pauses once idle and costs no compute.
   Beam's setting does not delete it.
- **AWS machines** (`aws`):
   every `run-commit` create sets the end inside the machine and an Amazon scheduler one-time schedule,
   24 hours after it starts unless another end is named.
   A killed `run-commit` machine is also ended by a later `mvm --backend aws` command
   through the run-owned provider record.
- **Beam containers** (`beam-container`):
   Beam's `--ttl` is the sandbox's lifetime.
   One made for `run` or `run-commit` lives 4500 seconds,
   the hour one command may take and fifteen minutes more;
   one made by `create` lives 900 seconds.
   That a lifetime ends a container while a command runs in it rests on
   [Beam's sandbox page](https://docs.beam.cloud/v2/sandbox/configuration),
   read on 2026-12-24 about the SDK's same setting;
   neither lifetime was tried on a real container for this.
- **Google Cloud Run** (`gcloud-run`) makes a job,
   not a machine,
   and mvm sets no end on it.
- **Hetzner Cloud** and **OVHcloud** offer no such setting:
   no field of the request that creates a server or an instance ends it later
   (their API descriptions read on 2026-12-24).
   A machine a killed `run` left there stands and bills until `destroy` ends it.
- **libvirt** and **Podman** run on this computer,
   and mvm sets no end on them.

Every provider whose own end is far off or absent
(Beam,
Beam containers,
Hetzner Cloud,
OVHcloud,
libvirt,
Podman,
AWS,
and Google Cloud when its own day has not come) is covered by the run-owned provider record:
a later `mvm` command for that provider has the machine a killed run left ended in the background,
and the next one says so once.
A record whose process still runs,
a process number another program reused,
a machine a person made with `create` and a machine of another computer are never ended.
The provider listings remain the authority for whether the machine still stands.
On Google Cloud,
a `run-commit` machine carries `mvm-run-commit=<run name>` and `mvm-run-host=<random mark of the data folder>`.
A gcloud `list` or `leftovers` command starts a sweep of this data folder's machines
in the background beside its own work;
a `run-commit` starts it beside its own setup.
`create`,
`exec`,
`push`,
`pull` and `shell` start none.
The sweep looks at most once in ten minutes for this data folder,
decided by the time of a small stamp file before any worker process starts:
a machine standing ten more minutes costs a sixth of its hourly price,
which is cents.
An atomic claim lets two commands at the same moment start one sweep.
The sweep looks for machines carrying `mvm=true`,
this data folder's `mvm-run-host` mark,
and a non-empty `mvm-run-commit` run name.
Every machine whose run-name lock no living process on this computer holds is ended,
and its disk removed,
whether the worktree is this one or another.
A lock whose owner lives in another process namespace counts as alive,
because its process number names another process here or none.
The sweep never touches the machine of such a lock,
which its provider ends after one day,
and after that day the next `run-commit` of the same name takes the lock over.
A machine of a run whose lock a live process still holds,
a machine of another computer or data folder,
and a machine from `create` are never touched.
The sweep decides by the lock,
never by age,
so a slow run,
a run still setting up,
and a run waiting for quota are left alone.
A later `run-commit` of the same worktree still removes its own gone run's machine
before it makes its own,
since that run holds the lock itself.
One line names each ended machine,
and the next gcloud command prints it on standard error;
a failed listing changes nothing and leaves one line too,
never failing the command.

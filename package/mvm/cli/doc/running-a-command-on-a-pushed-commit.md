# Running any command in a checkout of a pushed commit

`mvm run-commit` runs one command line in a checkout of the current worktree's commit,
or of the commit `--commit <revision>` names,
on a fresh machine and returns that command's output and exit code.
It knows nothing of tasks,
so any shell command line works.
A line of several steps goes on after one that fails,
as in any shell,
and the exit code is that of the last step:
join steps with `&&` when a failure is to end the line.

```sh
# Run one command line on a fresh machine from the worktree's prepared template
mvm --backend beam run-commit -- uname -a

# Run one command line in a checkout of an earlier revision
mvm --backend beam run-commit --commit HEAD~1 -- uname -a

# Keep the job on a virtual machine when a virtual-machine need is declared
mvm --backend auto run-commit --needs-vm kernel-modules -- uname -a

# Name the worktree's template and fresh machine with words that say the work
mvm --backend beam run-commit --prefix fix-lint -- pnpm test

# Name the worktree's template explicitly
mvm --backend beam run-commit --name build-box -- pnpm test

# Ask for a 100 GiB disk on a provider that can choose one
mvm --backend gcloud run-commit --disk-gib 100 -- pnpm test

# Bring a named guest file back to the caller's working folder
mvm --backend beam run-commit --pull logs/report.txt -- pants --no-pantsd export-codegen //package/logger/core:test.unit

# Put a local file on the machine before the command starts, and name its guest target
mvm --backend gcloud run-commit --push results.bin --push local.bin=logs/input.bin -- sha256sum results.bin

# Write the machine's name to a file once mvm exec can reach it
mvm --backend gcloud run-commit --write-machine-name machine-name.txt -- pnpm test

# Start the command again elsewhere when a spot machine is taken away
mvm --backend auto run-commit --again-when-taken-away -- pnpm test

# Start the command again on another zone or region of one named provider
mvm --backend gcloud run-commit --again-when-taken-away -- pnpm test
```

The command runs on `beam`,
`gcloud`,
`libvirt`,
`aws`,
`hyper-v` (Linux machines,
through a host named in `~/.config/mvm/hosts.jsonc`,
keeping no template so far) and `auto`.
`--again-when-taken-away` runs with `--backend auto`,
`--backend gcloud`,
`--backend aws`
and `--backend beam`,
and is refused on `--backend libvirt`,
`--backend utm`
and `--backend hyper-v`,
whose machines run on computers of your own that nobody takes away.
With the option,
a run whose provider took the machine back,
or whose machine went away for a reason that is not the command's own,
including after the command ended and before a named `--pull` file came back,
runs the command again from the beginning,
at `--backend auto` on the next offer with the provider that just lost a spot machine last in the spot order,
and at one named provider on that provider in another zone or region than the lost machine when it offers one,
putting the lost place last.
After a second machine is taken away the next one is not spot,
unless `--rental spot` was asked,
so the run ends by itself,
with status 121 when that one is lost too.
Each new start prints one line naming the machine taken away,
its zone when known,
how long it ran and where the command runs now,
with the new machine's zone when known;
what the command printed before stays printed,
and `--pull` files come only from the run that ended.
A command that ended with a status of its own is never run again,
also when that status is 121 by chance,
where the port reports a lost connection apart from an exit status;
a provider port that answers only an exit status cannot tell the command's own 121 apart from a gone machine,
so there its 121 counts as gone and runs again.
A run that gives up because no machine could be had ends with status 120 and a sentence naming the refusal:
the quota was still full at its `--quota-wait-seconds` deadline,
no zone or machine type had room,
a provider did not answer its create,
every place `--backend auto` asked refused for lack of machines,
no place was left to ask and the listing of at least one provider could not be read,
or a provider refused its create for lack of machines.
Such a run started no command,
so a caller may run the command elsewhere.
A machine that was made and then did not answer SSH keeps status 1,
as do wrong options,
a missing sign-in,
a malformed configuration,
a name that is taken,
an interruption,
a wrong backend,
a missing tool,
an unpushed commit,
a setup failure,
a signal,
and a job no provider has an offer for although every listing was read.
A command whose own exit status is 120 is returned as it is,
and the refusal sentence on standard error tells that apart from a run that rented no machine,
as the gone sentence does for 121.
`SIGINT` and `SIGTERM` between two machines end the run,
and the machine of an earlier start has already been destroyed.
Before a rented `run` or `run-commit` that names neither `--vcpus` nor `--memory`,
`mvm` prints one plain line on standard error saying which size it took from the job's run records (or the default floors when there is no history),
why,
the median cost and run time it rests on,
and that `--vcpus` and `--memory` name another size.
After a measured run on `run` or `run-commit`,
`mvm` prints one line on standard error naming the machine kind and size,
setup and command time,
cost at the create's hourly price,
and a named after-command span when the guest wrapper took at least one second after the command ended,
or a named `sync before template save` span when a kept template's flush took at least one second,
and average and highest processors used of the rented vCPUs,
with an optional second line suggesting a larger or smaller size and saying one run is no proof.
When the kernel ended a process of the command because the machine ran out of memory,
a line before them says so and names `--memory`.
Pass `--no-run-report` to leave all of these off and skip the guest measurement and record for a caller that parses standard error or does not want the measuring cost;
the record shape is in [what a run record holds](what-a-run-record-holds-and-how-a-backend-reads-it.md).
`--disk-gib <GiB>` asks a fresh machine for a disk of at least that size.
Google Cloud,
Amazon,
libvirt,
Hyper-V and UTM Linux set it in their request;
Beam,
Beam container,
Google Cloud Run,
Podman and UTM macOS or Windows refuse it in one sentence naming the provider,
and `auto` passes such a provider over with that sentence.
An image that needs more than was asked gets what it needs.
A kept disk or template (Google Cloud's kept boot disk and libvirt's kept qcow2)
smaller than the size asked is not used:
a larger one is made and one line says so.
A kept disk or template at least that large is used.
The Beam backend boots from a saved Beam template;
Google Cloud attaches the worktree's kept boot disk,
or creates a fresh one from the Ubuntu image on the first run;
libvirt boots a guest from the worktree's qcow2 template under `~/.local/share/mvm/run-commit/`,
or from the baked Ubuntu base template on the first run;
the virtual provider runs the same preflight once,
then tries this workstation while `LXO` admits the job,
then the offers that meet the job's declared `--needs-vm` needs,
cheapest first.
A job that declares no need runs on this workstation's Podman when its toolchain and the `LXO` probe admit it,
then on the cheapest offer:
a virtual machine,
or Beam's container sandbox from Beam's default Ubuntu image,
neither of which keeps a new template of such a job.
A command that needs the repository's build tools gets no Beam container,
because its Ubuntu 22.04 is too old for the pinned `cargo`
([what was seen](what-a-beam-container-run-commit-starts-from.md#a-build-that-needs-the-pinned-tools));
Beam's virtual machine costs the same.
Google Cloud Run jobs have no run-commit port because a job has no standing
filesystem between executions and refuses file push and pull,
so the chain logs that reason and passes Cloud Run offers over.
A virtual-machine job runs on this workstation's libvirt first when the `LXO` probe and the local toolchain admit it,
then on the cheapest virtual-machine offer.
The virtual provider records the provider that ran the ephemeral machine and names it in the answer.
When no offer can run the job,
the refusal names every offer tried or passed over and says that
`--needs-vm` allows a virtual machine when the job needs one.
On `aws`,
each run rents a fresh Ubuntu 26.04 machine,
checks out the pushed commit,
runs the command line as root,
streams its output,
brings back any `--pull` file,
ends with the command's exit code and destroys the machine.
It keeps no template,
image,
disk,
schedule or record of the checkout between runs;
the standing resources described in [What stands in the account](the-aws-backend.md#what-stands-in-the-account) remain.
`--location` names the regions searched and without it every enabled region is searched.
A run needs the AWS CLI sign-in and Amazon's Session Manager plugin that `create` needs.
It spends real money on the rented machine at its spot or on-demand hourly price,
and the report gives the cost over setup and command time.

Only a pushed commit can be checked out,
because the machine fetches it anonymously from the public remote the worktree configures;
the remote URL is stripped of credentials,
query and fragment.
`--commit <revision>` takes any revision `git rev-parse` takes and runs the machine in a checkout of that commit,
whatever the worktree has checked out.
The refusal of a worktree with uncommitted or untracked changes does not apply when `--commit` names the revision,
because the machine is not expected to hold those files.
Before any machine is made the command refuses a worktree with uncommitted or untracked changes unless `--commit` names the revision,
and a commit the remote does not hold,
naming the push command to run.
A commit counts as pushed when any branch or tag the remote lists names it,
when this checkout's objects show one of those tips reaches it,
or when the remote answers a fetch of that exact commit at the anonymous URL the machine fetches from,
so a commit that another push moved past on the same branch is still taken,
and a shallow checkout does not refuse it.
The check asks the remote for the tips of its branches and tags,
reads reachability on this checkout's objects without network,
and otherwise fetches that one commit into an empty bare repository of its own,
with depth one,
no tags,
no folder listings,
no file contents,
and removes that repository afterwards.
A commit this checkout holds cannot answer for the remote,
so a commit never pushed is still refused,
and a refusal says when the remote did not answer at all,
apart from when it did not hold the commit.
The guest gives Git's fetch a low-speed abort for the machine,
and the command that follows has none:
a rented data-centre machine (Beam,
Google Cloud,
AWS) uses 1,000,000 bytes a second for 60 seconds,
the value this repository's GitHub workflows use,
and a machine behind the owner's own line (Hyper-V,
libvirt,
UTM,
Podman) uses 100,000 bytes a second for 60 seconds.
A healthy fetch at Beam took 5 to 40 seconds for this repository's 288 MB pack,
and two healthy fetches carried nothing for their first 20 seconds while GitHub prepared the pack,
so the 60 second window does not end a healthy fetch;
a connection that trickles at some 70 kilobytes a second,
as two did at Beam,
is ended,
as [the troubleshooting record](../../../../doc/troubleshooting/beam-git-fetch-trickles-on-one-connection.md) describes.
The guest removes a half-written `shallow.lock` before each try and tries the fetch three times on the same machine,
where a new fetch opens a new connection.
It prints one line on standard error for each failed try and for a later try that succeeds,
such as `mvm run-commit: fetch attempt 1 of 3 failed with exit status 128; trying again`,
`mvm run-commit: fetch attempt 2 of 3 succeeded` or
`mvm run-commit: fetch attempt 3 of 3 failed with exit status 128; giving up`.
When every try fails,
setup ends with status 125 before the command starts,
so no template is kept from the run and the caller may take another machine.
The guest resets tracked files to that exact commit and deletes every other file,
so a later run starts with the same files as a first one and no test reads what an earlier run built.
Only folders whose own tool compares them with their sources stay in the worktree's template:
`node_modules`,
Cargo's `target`,
`.pants.d`,
`.gradle`,
`.kotlin`,
and `build` beside a Gradle build file.
The template is a cache,
never a place to keep results:
a run that finds no room in one zone starts fresh in another.
Bring files back with `--pull`.
A run without `--name` derives words from the worktree's branch (or its folder name when the branch names none):
whole words,
with the leading branch kind (`feat`,
`fix`,
`chore` and their siblings),
the package scope that follows (while it names a folder under `package/` and more words follow),
and small words (`a`,
`an`,
`the`,
`of`,
`for`,
`with` and their siblings) left out,
cut at a word boundary to each place's own name limit,
then a short hash of the canonical path,
so the same worktree finds its warm template again and another worktree never does,
and the name shows no account,
folder path,
address or e-mail address.
The name is built separately for each place from that place's own limit:
Beam allows at most 24 lowercase letters,
digits and hyphens for a machine name with `mvm-` included and the same 24 for a template name passed as it stands,
and its console shows the words in the machine's metadata and the template's description;
Google Compute Engine allows at most 63,
Amazon 51 after `mvm-`,
and the local backends take the same shape.
A machine name puts the words first and then `-e` and the place's own random hexadecimal digits:
4 for Beam where 20 characters remain,
8 for Google Cloud and the rest,
so two runs started at once collide with chance 1 in 65,536 on Beam and 1 in 4,294,967,296 elsewhere,
and mvm asks again with fresh digits when a name is taken.
`--name` names both the kept template and the fresh machine:
the machine carries the words of `--name` cut to the place's limit with its random digits,
and the template keeps the exact name when it fits that place;
a name too long for a place is shortened there before anything is made from whole words at the front and a digest of the full name,
so two long names with one beginning stay apart and the same name finds its template again,
and one line says the name it is kept under.
`--prefix` takes words of your own,
or a round's two lowercase letters as before,
to name the ephemeral machine;
it wins the machine's words when both `--name` and `--prefix` are given,
while `--name` still names the template;
caller words come first and are not thinned,
and a prefix with no letter or digit is refused with what is allowed.
A newer mvm still finds a warm template an older mvm named with `wt-` or two letters and a hash,
and an older mvm beside it does not remove a template the newer one made.
Every run makes a fresh ephemeral machine named with the same words and a random suffix and destroys it when the run ends,
on success,
failure or a signal,
so no machine stays alive between runs.
Ten real worktrees this naming was tried on get these names (the random suffix changes per run):

```text
# package/mvm/cli/doc/running-a-command-on-a-pushed-commit.md: names ten worktrees get
worktree | Beam machine | Beam template | Google machine | Google template
feat-mvm-cli-the-memory-of-a-rented-machine-follows-its-processors | mvm-memory-rented-e6026 | memory-rented-0e03e855 | mvm-memory-rented-machine-follows-processors-e94140cd2 | mvm-memory-rented-machine-follows-processors-0e03e855
fix-git-policy-cli-a-push-that-waits-for-another-says-so | mvm-push-waits-e36b5 | push-waits-bbf42ae7 | mvm-push-waits-another-says-so-efc609aa1 | mvm-push-waits-another-says-so-bbf42ae7
feat-windows-firewall-joined-wfwc | mvm-joined-wfwc-eb371 | joined-wfwc-6fee6f21 | mvm-joined-wfwc-e2898ae3c | mvm-joined-wfwc-6fee6f21
music-player-android-a-million-songs-are-read-back-once-after-a-restart | mvm-million-songs-ec102 | million-songs-89867bfa | mvm-million-songs-read-back-once-after-restart-e17cdafce | mvm-million-songs-read-back-once-after-restart-89867bfa
music-player-desktop-headphones-and-a-usb-stick-in-a-windows-guest | mvm-headphones-usb-e8100 | headphones-usb-1b0ef9de | mvm-headphones-usb-stick-windows-guest-eeb8f1412 | mvm-headphones-usb-stick-windows-guest-1b0ef9de
perf-mcp-mvm-a-backend-is-loaded-at-its-first-use | mvm-disk-busy-half-ea9d0 | disk-busy-half-b41ec08e | mvm-disk-busy-half-time-sends-work-away-e366f20dc | mvm-disk-busy-half-time-sends-work-away-b41ec08e
test-pi-shared-subagent-driver-the-tests-pass-on-a-github-runner | mvm-tests-pass-ebd7f | tests-pass-fc04bfd9 | mvm-tests-pass-github-runner-e56712780 | mvm-tests-pass-github-runner-fc04bfd9
fix-mvm-cli-a-run-keeps-its-own-time-marks | mvm-run-keeps-own-ea859 | run-keeps-own-e13a700f | mvm-run-keeps-own-time-marks-e474fda07 | mvm-run-keeps-own-time-marks-e13a700f
ci-release-takes-a-commit-the-push-checks-passed | mvm-push-checks-e8207 | push-checks-69a50483 | mvm-push-checks-closure-rule-looks-crates-change-e3edf27e1 | mvm-push-checks-closure-rule-looks-crates-change-69a50483
refactor-mvm-cli-uses-the-shared-gradle-switch-of-libraries | mvm-uses-shared-ef512 | uses-shared-2dcc0f3e | mvm-uses-shared-gradle-switch-libraries-e2eee704a | mvm-uses-shared-gradle-switch-libraries-2dcc0f3e
```

The template holds the pinned toolchain and the checkout:
a run boots from the template when it exists.
Each run prints one plain line when its machine starts and one when it ends.
The start line says it starts from what was kept for the template on that provider,
or that it starts from nothing and why.
The end line says what it kept for the next run of this name and until when,
or that it kept nothing and why.
On Beam the template expires 24 hours after it was made and the next `run-commit` at Beam removes it beside its work,
or sooner with `mvm --backend beam remove-template <template name>`.
On Google Cloud the boot disk is kept 24 hours after it was made and removed sooner with `mvm --backend gcloud remove-template <template name>`.
On Amazon,
Hyper-V,
UTM and in a container no template is kept between runs.
On Beam and Google Cloud the run executes setup as one guest phase and the typed command as the next.
On Google Cloud,
when the worktree has no template yet,
the template disk is labelled after setup and before the command starts,
so a first command that fails still leaves a warm setup;
otherwise the template is saved after the command,
when the command ended without an interruption or a lost connection.
On Beam the snapshot template is saved once,
after the command ended without an interruption or a lost connection,
never before the command,
so saving it neither delays the command nor freezes a machine while the command runs.
Beam's template keeps files written but not flushed,
so its guest scripts never run `sync`.
Google Cloud keeps the machine's boot disk as the template,
so its command phase flushes the disk only when the run keeps a template,
after the command and before the save,
never in the setup phase,
and lowers `vm.dirty_background_bytes` at the start of setup so writeback starts early;
a run that keeps no new template flushes nothing.
The measurements and the exact flush rules are in
[what flushing a guest disk costs](what-flushing-a-guest-disk-costs-and-when-it-runs.md).
A setup phase that fails,
or a run whose connection is lost,
saves no template.
Google Cloud keeps the machine's own boot disk as the template after a clean end,
labelled in place;
a run without a clean end deletes it with the machine.
The local libvirt port still saves its template after the command.
What a run changes outside the checkout is still kept in the template that is saved after the command;
keeping those changes out is a separate task that stays open.
A kept template holds the run's checkout,
ignored build output and installed packages,
and temporary files are not kept:
when a provider's template is a snapshot of a running machine,
as on Beam,
setup makes a fresh empty `/root/mvm-run-commit/tmp` of mode 1777
and bind-mounts it on `/tmp` before the checkout,
so a file an earlier run left in `/tmp` is gone
and the next run sees an empty `/tmp`;
a provider whose template boots afresh gets an empty `/tmp` from boot.
A listed template whose disk is gone is replaced in one line and the run makes
a new one without asking other zones for it.
On Google Cloud the kept template disk is chosen after the leftover machine takeover,
from the disks that remain after a gone run's machine and disks are removed,
and no extra disk listing is made for it.
A kept disk that goes away between that choice and the instance create is said in one line to be gone,
and the run goes on with the stored dev-tools image;
only that missing-disk refusal for that kept disk falls back,
and every other refusal still ends the run.
The guest command's global Git configuration is an empty file under `/root/.mvm/gitconfig` of its own run,
which `git config --global` may write,
not `/dev/null`.
Before a machine is rented,
`mvm` prints one line on standard error naming in plain words what the machine will carry for the command:
rust (Rust and a C compiler),
npm (the repository's npm packages),
android (the Android SDK and Java),
java (only the JDK),
pinned-tools (the repository's pinned build tools),
windows-target (the Windows Rust target and its linker),
qml (the Qt QML runtime) and desktop (the desktop packages),
with the word of the command,
the package folder it names,
or the `--needs` value that asked for each one.
What the stored image already carries is not listed.
When no tool name in the command was recognized,
the line says so first,
because then something the hidden command needs is probably missing:
a command hidden in an encoded script is not seen.
Add a missing need by name,
without naming a tool in the hidden command itself:
`--needs android`,
`--needs java`,
`--needs rust`,
`--needs npm`,
`--needs pinned-tools`,
`--needs windows-target`,
`--needs qml`,
`--needs desktop`,
or `--needs <package folder>`,
such as `--needs package/music-player/android-app`,
which adds what that package needs.
An unknown name is refused before a machine is rented,
with the list of names above.
`--needs pinned-tools` also runs the repository's `chromapm` in the checkout and installs every tool of `chromapm.lock.json` for Linux x86-64,
linking each program into `/usr/local/bin` where that name has no link.
The preparation installs the locked Pants release whose version,
URL and SHA-256 digest `chromapm.lock.json` records,
checks the download against that digest,
and links it as `pants`.
It also installs the locked `cargo-shadow` release the same way and puts its folder before the toolchain on `PATH`,
with the host's shared build folders and private Cargo state turned off.
[What `cargo-shadow` does on a `run-commit` machine](what-cargo-shadow-does-on-a-run-commit-machine.md)
says what holds there.
It also puts the checkout's `node_modules/.bin` on `PATH`,
so a package task runs as `pants --no-pantsd export-codegen //package/<path>:<task with later colons as dots>`
as it does on the workstation.
The preparation links the static podman archive's binaries and its `usr/local/lib/podman` helpers
(`conmon`,
`netavark`,
`aardvark-dns`,
`rootlessport`,
`catatonit`),
so a package's container fallback finds a working `conmon`.
When the command names Android or Gradle work,
the preparation installs the locked Android SDK and JDK from `chromapm.lock.json`,
checking each archive against the lock's SHA-256 digest,
and exports `ANDROID_HOME`,
`ANDROID_SDK_ROOT` and `JAVA_HOME` for the command.
It also writes the repository's [switch of library sites](../../../gradle/switch-library-sites/README.md)
into `init.d` of the machine's Gradle user home,
on every run,
as `switch-library-sites.init.gradle.kts`,
and removes the script earlier releases wrote there:
each download from Maven Central is asked of Google's copy first
and of Maven Central second
(what it covers and does not,
and the Gradle releases it is tested with,
is in that README).
An Android emulator needs KVM,
which Beam machines do not offer,
so a Beam run cannot start one.
A failure to update the template is logged and leaves the command's status and output alone.
A create that fails,
is refused,
is interrupted or is ended at its deadline removes the machine it made,
and an error-state machine it made is removed before its refusal is reported;
when that removal fails,
the error says so and names `mvm --backend beam list` and `mvm --backend beam destroy <name>`.
A run ended by `SIGINT` or `SIGTERM` destroys its machine before it re-raises the signal,
and a run that cannot confirm its machine gone says so and ends nonzero,
as `mvm run` does.
On Google Cloud the delete of a `run-commit` machine whose kept template disk stays is answered once Google returned the operation for the delete request,
which Google carries out without the run;
a refused or unanswered delete request still says the machine may stand and ends nonzero,
and a machine Google still lists as stopping is waited for by the next run and left alone by the gone-run sweep,
so neither removes the kept template disk it boots from.
Two local callers of one template are kept apart by a lock,
with a message saying to wait for the first command to finish or use another `--name`,
and the guest script also holds `flock` on the checkout for callers on other hosts.
A caller killed in the middle leaves a lock the next caller clears when the old owner is gone.
The command prints the command's output while it runs,
writes mvm's own progress to standard error,
and exits with the command's status.
On Google Cloud the command belongs to the guest:
it starts detached there with its output and exit status kept in files while it runs,
so a dropped SSH connection reconnects from the last byte the caller read instead of ending the command.
Before a reconnect the machine is looked up again;
a listing that got no answer is asked again with pauses for a bounded time,
and the connection keeps trying,
while only an answer that named no machine,
or named it stopped or terminated,
ends the run with status 121 and a sentence naming it.
A wait in which every listing try stayed without an answer says this computer got no answer from gcloud,
not that the machine is gone.
[What a dropped connection does to a command](what-a-dropped-connection-does-to-a-command.md)
names what each backend's source does and why a silent Google Cloud session
broke off after about twenty minutes before the keep-alive option was added.
The guest script carries no disk weight because a Beam machine's current kernel cannot apply one:
Beam's Ubuntu 24.04.5 image runs kernel 6.18.64 with no `io.weight` file,
no iocost (`CONFIG_BLK_CGROUP_IOCOST`),
no BFQ (`CONFIG_IOSCHED_BFQ`) and no I/O priority cgroup support,
and `workload.slice` enables only the `memory` controller;
a systemd `IOWeight=` property would be recorded without kernel enforcement.
[What disk weight a Beam machine's work carries](what-disk-weight-a-beam-machines-work-carries.md) records the probe,
the readings and what would change that:
a kernel with iocost or BFQ and the `io` controller enabled.
Each `--pull PATH` names a guest file to copy to the caller's working folder under its file name before the machine is destroyed;
a relative path starts at the checkout root.
Each `--push PATH` or `--push LOCAL=TARGET` puts one local file on the machine after the checkout stands and before the command starts,
at Beam and at Google Cloud,
with `=` or `\` in a name written `\=` or `\\`;
a bare path goes to that path below the top of the checkout,
a relative target starts at the checkout root,
and a target outside the checkout must lie below `/tmp`,
`/var/tmp` or `/home/ubuntu`.
The file is removed after the command and its `--pull` files are read and before the template is kept;
a run whose machine was taken away or interrupted before that can leave a pushed file in Google Cloud's kept disk.
`--write-machine-name FILE` writes the ephemeral machine's name to `FILE`,
as `mvm exec` takes it and nothing else (no trailing newline).
A file an earlier run left at `FILE` is removed before anything is rented,
so a script may wait for the file to appear;
its folder must exist and be writable before a machine is rented,
and a missing or unwritable folder is an error before anything is rented.
The file is written beside its path and renamed into place once `mvm exec` can reach the machine,
so a reader never sees half of it.
When the run replaces the machine,
through `--again-when-taken-away` or another provider of `auto`,
the file is replaced with the new machine's name.
The file is removed once the run's machine is destroyed,
and it stays when the machine is kept.
A named file that cannot be copied out is reported,
and a run whose command succeeded exits 1 when a named file did not come back.
When a pull fails because the machine is gone,
as a provider's answer says,
that loss counts as a machine loss:
the run says the machine is gone,
ends with status 121,
saves no template,
logs a spot machine as taken away,
and with `--again-when-taken-away` runs the command again on a new machine.
A command that itself failed before its machine was lost has both said,
the command's status and the machine's loss,
and ends with the loss status.
A file missing on a machine that stands keeps the pull failure words and status above.

On Google Cloud the worktree template is one Compute Engine boot disk named
from the worktree template under mvm's prefix,
labelled `mvm=true` and `mvm-template=<template name>`.
The first run creates it from the Ubuntu image and the machine's boot disk;
later runs attach the kept disk with `auto-delete=no`,
so deleting the ephemeral instance leaves the template disk.
The kept disk's zone is tried first,
for every machine type there that meets the ask,
cheapest first and spot before standard,
then another zone preparing from the start only when none of them can be made;
one line says why the run left the kept disk behind.
A normal end,
including a failed command,
keeps the template disk,
which holds the run's state after its command ended;
a run that ends without a clean end (interrupted or lost connection,
or a setup failure) deletes the template disk with its machine,
because the run boots the kept disk itself rather than a copy:
copying the 20 GB template disk was measured over ten seconds
(snapshot and publish alone took 61 s,
11:57:44 to 11:58:45 on 2026-12-25),
so the run boots the kept disk directly and the next run makes a new template
when one was thrown away;
a run that failed before its command started,
during checkout or preparation,
exits 125 and keeps no template,
removing the unclaimed candidate disk when it made one;
interrupting or refusing the first run before the template existed removes the unclaimed candidate disk.
A second machine attaching the same disk is refused by Compute Engine's
single-writer attachment and reported as a busy template,
leaving the disk untouched.
The guest command runs under
`sudo --non-interactive -- systemd-run --scope --expand-environment=no --slice=workload.slice --property=IOWeight=10 --`,
the scope the probe read `io.weight` in on a fresh Ubuntu 24.04.5 guest;
a guest without `io.weight` runs without the weight and prints one line saying why.
So on Google Cloud the command is root and its checkout lies below `/root`,
which the login account `ubuntu` may not enter,
unless `--as-normal-user` asks for the ordinary account described next.
`--as-normal-user` runs the command line as the ordinary account `ubuntu`,
which can use `sudo` without a password.
The checkout,
the account's home and Cargo folders,
the run's Git configuration,
the temporary folders,
`/opt/mvm-dev-tools` where rustup adds a toolchain,
and pnpm's store belong to that account.
pnpm's store path is asked of pnpm in the checkout (`pnpm store path`),
never spelled in mvm;
a checkout without `pnpm-lock.yaml`,
or a machine without `pnpm`,
asks nothing.
`/etc`,
`/usr`
and the folders the image's own services use stay root's.
Without the option nothing changes and the command runs as root.
`--pull` and GCloud `mvm pull` therefore read as root when the path lies below `/root`:
root copies the named file into a folder of `ubuntu`,
`scp` fetches that copy,
and the copy is removed.
When that fails,
root reads the file over SSH as base64,
which needs neither `scp` nor room on the machine for a copy;
that way holds the whole file as one text and ends at about 400 MB.
A file the login account may reach is fetched directly with one `scp` connection,
with no second connection for root.
When both ways fail,
the message holds what each answered and what stands at the path on the machine
(`namei --long` and `ls -l`,
read as root),
and a `run-commit` machine is destroyed only after that.
GCloud `mvm push` is the same twice in reverse:
a target the login account may write goes directly through `scp`,
a path below `/root` is staged with `scp` for root to install,
or written by root from base64 on SSH input,
with the same about 400 MB bound on the way without a copy.
A kept template disk expires 24 hours after it was made,
the owner's decision of 2026-12-23
("We make every such image expire in 24h - this is also to ensure the image never gets too stale.")
that stored dev-tools images follow too.
Any `mvm --backend gcloud` command that lists disks ends expired kept disks it sees,
also those of other names,
in the background of its own work:
nobody waits for the removal,
and a refused removal never fails the command,
while two commands at once each ignore the other's removal refusal.
A disk attached to a machine,
a disk without both `mvm=true` and a non-empty `mvm-template` label,
or one whose template name a live local `run-commit` holds the lock for is never touched by the background sweep;
a run holding its own template's lock still replaces its own disk older than a day.
A background removal that fails leaves one line in the provider-record folder's gcloud-kept-disk-messages folder,
and the next command that lists disks names once how many failed and the last reason.
From another computer a run whose kept disk was deleted just before it attaches
it meets a template whose disk is gone and prepares a new one.
When a region's disk limit is near,
less than one disk's room left under the quota the provider reports,
a run goes on without keeping its new template disk,
removes it with its machine,
and says so in one line.
When a region's disk limit refuses the new boot disk,
the run removes the oldest unused kept disk in that region,
keeps the new disk in its place,
and tries that region once more;
with no unused kept disk there it moves to the next region as before.
`mvm --backend gcloud leftovers` names each kept template disk with its zone,
label and age,
and `mvm --backend gcloud destroy --all --no-enforce-one-round` reports fresh ones as kept templates
and ends expired ones.
`mvm --backend gcloud remove-template <template name>` removes a kept disk that
carries the `mvm=true` and `mvm-template=<template name>` labels and that no running machine has attached;
it refuses a disk without those labels or a name that is a machine,
says what it removed,
and exits nonzero when it removed nothing.
A `destroy` given a template's name says it is a template and names that command.

A Google Cloud `run-commit` that receives `SIGINT`,
`SIGTERM` or `SIGHUP` removes its machine and the disk it made,
then ends with a failure;
a disk already saved as the worktree's template is removed with it too,
because the run boots that disk itself.
A later signal only says that the removal is still going,
and a gone reader of its output does not stop it.
A removal that fails is said so,
with the commands that remove what stands.

A run that is killed outright,
with `SIGKILL`,
can leave a disk,
and a machine.
The disk carries from its creation the labels `mvm-run-commit=<run name>`
and `mvm-run-host=<random mark of the data folder>`.
Every Google Cloud `run-commit` starts by listing the disks of its zones.
It removes a disk of its own name that no machine uses and that carries its mark,
because it holds that name's lock.
It removes an expired kept template disk of its own name and data folder too,
so a fresh candidate disk can be prepared under that name.
It names every other disk labelled `mvm=true` that no machine uses and that is no kept template,
with the command that removes it,
and removes none of them.
It ends expired kept template disks of other names in the background as the other gcloud commands that list disks do.
It makes no disk in a zone where a disk of its name stays.
`mvm --backend gcloud remove-template <run name>` removes a disk a run of that name left,
and refuses while such a run works on this computer.

A service manager's stop signals every process of its unit,
and kills them when its stop timeout ends.
A scope that runs `mvm` needs a stop timeout long enough for the removal
(`--property=TimeoutStopSec=300`).
When `mvm` removes a machine with a disk the run made,
it asks Google Cloud to delete both together.

[What a Google Cloud run-commit keeps between runs](what-a-google-cloud-run-commit-keeps-between-runs.md)
records the template disk,
lock and disk weight.

On `libvirt` the worktree template is one standalone qcow2 file under
`~/.local/share/mvm/run-commit/<template name>.qcow2`,
made from the same baked Ubuntu base template a local create uses.
A first run boots that base and saves the machine's clean disk as the template;
later runs boot an overlay whose hidden backing link names the template's own inode,
then shut the guest down
([how long it waits](the-images-and-how-they-are-baked.md#how-run-commit-stops-its-guest)),
convert the machine's disk into a hidden part file and rename it over the template while the worktree lock is held,
so a failed conversion leaves the old template whole.
`mvm --backend libvirt leftovers` names kept local templates,
and `mvm --backend libvirt destroy --all --no-enforce-one-round` reports them as kept templates rather than deleting a warm cache.
`mvm --backend libvirt remove-template <template name>` removes one kept local
template from `~/.local/share/mvm/run-commit/`;
it refuses a name that is not a file in that store or that names a machine,
it removes the hidden backing links of machines that do not exist and that no live run is making,
and refuses a template whose backing file a standing machine names or whose lock a live run holds,
naming `mvm --backend libvirt destroy <machine>` for each standing machine and
`mvm --backend libvirt remove-template <template name>` once a live run ends;
it says what it removed,
and exits nonzero when it removed nothing.
A run-owned provider record whose process still lives keeps the link and template of a machine being made,
while a name or an age alone keeps neither.
`mvm --backend libvirt leftovers` names only templates `remove-template` can remove.
The background sweep after a cut-off run and the next `run-commit` of the template
remove a backing link a run killed between linking it and defining its machine left.
A `destroy` given a template's name says it is a template and names that command.
[What a local run-commit keeps between runs](what-a-local-run-commit-keeps-between-runs.md) records the template file,
the hidden backing link and the cleanup.

# cli-mvm

`mvm` makes a throwaway machine,
runs your commands in it,
and removes it again.
The machine is a virtual machine or a container:
on this computer,
rented in a cloud,
or on a Windows computer or a Mac you reach over SSH.

A machine exists from its creation until its destruction.
There is no pause,
stop or snapshot;
a clone takes the place of a snapshot.

## What it does

The recordings use the Beam provider and an invented machine named `dev-01`.
No account,
key or real machine is behind them:
a stand-in for Beam's `beam` command gives sample answers,
a stand-in for `systemd-run` takes the template bake that a first create starts,
and a sample price list lies where `mvm` keeps its copy of Beam's list,
which it otherwise reads from the network.

Create a Beam machine,
list it,
run a command in it,
and destroy it:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mvm/cli/asset/readme/create-exec-destroy-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/create-exec-destroy-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/create-exec-destroy-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/create-exec-destroy-in-zsh-still-light.svg">
<img src="asset/readme/create-exec-destroy-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: mvm creates a Beam machine, lists it, runs a command in it, and destroys it, leaving an empty list.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mvm/cli/asset/readme/create-exec-destroy-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/create-exec-destroy-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/create-exec-destroy-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/create-exec-destroy-in-bash-still-light.svg">
<img src="asset/readme/create-exec-destroy-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: mvm creates a Beam machine, lists it, runs a command in it, and destroys it, leaving an empty list.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mvm/cli/asset/readme/create-exec-destroy-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/create-exec-destroy-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/create-exec-destroy-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/create-exec-destroy-in-fish-still-light.svg">
<img src="asset/readme/create-exec-destroy-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: mvm creates a Beam machine, lists it, runs a command in it, and destroys it, leaving an empty list.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mvm/cli/asset/readme/create-exec-destroy-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/create-exec-destroy-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/create-exec-destroy-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/create-exec-destroy-in-pwsh-still-light.svg">
<img src="asset/readme/create-exec-destroy-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: mvm creates a Beam machine, lists it, runs a command in it, and destroys it, leaving an empty list.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.
The `mvm` progress lines carry timestamps and the backend's function tag,
and `mvm --backend beam exec` prints the guest command's output on standard output
and `mvm`'s own lines on standard error.

Print what a Beam create would take and what an hour costs:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mvm/cli/asset/readme/sizes-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/sizes-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/sizes-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/sizes-in-zsh-still-light.svg">
<img src="asset/readme/sizes-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: mvm --backend beam sizes prints the price of the spot, shared and performance tiers for the four-vCPU, 8 GiB default machine and marks spot as the tier a create would take.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mvm/cli/asset/readme/sizes-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/sizes-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/sizes-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/sizes-in-bash-still-light.svg">
<img src="asset/readme/sizes-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: mvm --backend beam sizes prints the price of the spot, shared and performance tiers for the four-vCPU, 8 GiB default machine and marks spot as the tier a create would take.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mvm/cli/asset/readme/sizes-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/sizes-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/sizes-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/sizes-in-fish-still-light.svg">
<img src="asset/readme/sizes-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: mvm --backend beam sizes prints the price of the spot, shared and performance tiers for the four-vCPU, 8 GiB default machine and marks spot as the tier a create would take.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/mvm/cli/asset/readme/sizes-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/sizes-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/sizes-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/sizes-in-pwsh-still-light.svg">
<img src="asset/readme/sizes-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: mvm --backend beam sizes prints the price of the spot, shared and performance tiers for the four-vCPU, 8 GiB default machine and marks spot as the tier a create would take.">
</picture>
</a>

</details>

## Start here

Every command names where its machine runs.
`auto` picks the place for you:
this computer while it has room,
then the cheapest offer that can do the job.
A rented machine costs money while it exists.

```sh
# package/mvm/cli/README.md
# See what a machine would cost, without making one
mvm --backend auto sizes

# Run one command on a fresh machine, which is removed when the command ends
mvm --backend auto run -- uname -a

# Do the same in a checkout of the commit you pushed
mvm --backend auto run-commit -- 'git log --oneline --max-count=1'

# Keep a machine for a while, use it, and remove it
mvm --backend auto create dev-01
mvm --backend auto exec dev-01 -- uname -a
mvm --backend auto destroy dev-01
```

`destroy` ends the machines one word names.
On Google Cloud,
`mvm --backend gcloud destroy --by run-name <name>` ends every machine `run-commit --name <name>` made,
whatever random digits their names carry or however the name was cut to fit,
including a create Google already accepted that the listing does not show yet,
and leaves every other machine standing;
when none stands it says so in one line and succeeds,
and a machine that could not be ended is named and the command fails.
When one of the two lists it reads cannot be read,
it still ends the machines the other list named,
then fails naming the list it could not read and saying a machine may still be on its way;
when both lists cannot be read it ends nothing and says so.
Other backends refuse `--by run-name` in one sentence.

`mvm destroy --all` needs `--prefix <words>` to end only the machines whose name begins that round's prefix,
with or without `mvm-` in front,
or `--no-enforce-one-round` to end every machine the backend manages.
A bare `mvm destroy --all` ends nothing:
it prints the machines that stand as `mvm list` shows them,
fails,
and names both ways on.
When no machine stands,
a bare `--all` says so and exits 0.
`--prefix` or `--no-enforce-one-round` without `--all` fails and says both forms to write.
A sweep goes on past a machine it could not end,
and past an incomplete listing,
then fails naming every machine that may still stand and every listing it could not read.
A prefix that matches nothing still fails when a listing was incomplete.
`rm` takes the same forms.

`create`,
`run`,
`run-commit` and `sizes` take `--rental spot|on-demand` to rent only a machine billed that way:
`spot` is spare capacity a provider may take back,
and `on-demand` is a machine it keeps.
Omitted keeps today's order at every place;
a backend that rents nothing refuses the option when named alone,
and `sizes` lists and prices only the kind asked for.
`--no-spot` asks for a machine the provider keeps and does not take back,
the same as `--rental on-demand`;
beside `--rental spot` it is refused in one sentence naming both words.

`run-commit` may be started in any folder of the worktree:
it reads the worktree from its top,
and `--pull` writes its files into the folder it was started in.

Before a `run-commit` machine is rented,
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
When no tool name in the command was recognized,
the line says so first.
Add a missing need by name with `--needs rust`,
`--needs npm`,
`--needs android`,
`--needs java`,
`--needs pinned-tools`,
`--needs windows-target`,
`--needs qml`,
`--needs desktop`
or `--needs <package folder>`,
once for each need:
a second word without its own `--needs` is refused.

`run-commit --as-normal-user` runs the command line as an ordinary account that
can use `sudo` without a password instead of root.
The checkout,
home and temporary folders of the command,
the pnpm store asked of pnpm in the checkout,
and `/opt/mvm-dev-tools` belong to that account,
while `/etc`,
`/usr`
and what the image's own services use stay root's;
mvm's own checkout,
tool and cache steps still run as root.

`run-commit --push <path>` copies one local file to the machine after the checkout stands and before the command starts,
at Beam and at Google Cloud;
`--push <local path>=<target>` writes it at the target,
where `=` or `\` in a name is written `\=` or `\\`,
and a bare path goes to that path below the top of the checkout;
both may stand several times,
a relative guest target starts at the checkout root,
and a target outside the checkout must lie below `/tmp`,
`/var/tmp` or `/home/ubuntu`.
A missing local file,
a folder,
an unwritable outside target and the same target twice are refused before anything is rented,
and other providers refuse `--push` in one sentence.
The file is removed after the command and its `--pull` files are read and before the template is kept;
a run whose machine was taken away or interrupted before that can leave a pushed file in Google Cloud's kept disk.

`run-commit --write-machine-name FILE` writes the ephemeral machine's name to `FILE`,
as `mvm exec` takes it and nothing else,
once `mvm exec` can reach the machine.
An older file is removed before anything is rented and the folder checked then,
the file follows a replacement machine,
and it is removed when the machine is destroyed or stays when the machine is kept.

`create`,
`run-commit` and `sizes` take `--disk-gib <GiB>` to ask for a disk of at least
that many gibibytes.
Google Cloud,
Amazon,
libvirt,
Hyper-V and UTM Linux set it in their request;
other providers refuse it in one sentence naming the provider,
and `auto` passes them over.
A kept disk or template smaller than the ask is not used,
a larger one is made with one line saying so,
and an image that needs more than was asked gets what it needs.
`mvm sizes` prints the local guest's disk and its cost lines leave cloud disks out,
so a cloud disk is billed beside the machine.

`mvm --backend gcloud run-commit --keep-no-disk` leaves no disk,
snapshot or template of the run behind when it ends.
It starts from a fresh disk of the day's image instead of a kept disk of the run's name,
and no disk is saved when the command ends,
including a machine the provider took away
and a run ended early by a signal,
a failed setup
or a pull that fails.
A provider that keeps nothing anyway accepts the option unchanged,
and `auto` hands it on.
It carries no number and no name.

`run-commit` keeps a prepared template between runs of the same name on Beam and Google Cloud,
and keeps none on Amazon,
Hyper-V,
UTM or in a container.
Google Cloud keeps the machine's boot disk as the template and removes it 24 hours after it was made,
or sooner with `mvm --backend gcloud remove-template <template name>`;
Beam keeps its template 24 hours after it was made,
removes an expired one beside the next `run-commit` at Beam that this program made and no machine uses,
and removes one sooner with `mvm --backend beam remove-template <template name>`.
A normal end keeps the template,
including a failed command;
a signal,
a lost connection or a failed setup keeps none,
and a container-kind job that `auto` runs on a virtual machine keeps no new template when none stood.
Each run prints one plain line when its machine starts:
it starts from what was kept for the template on that provider,
or it starts from nothing and says why.
It prints one plain line when its machine is gone:
what it kept for the next run of this name and until when,
or that it kept nothing and why.

`mvm --backend gcloud run-commit --again-when-taken-away`,
also available with `--backend auto`,
`--backend aws`
and `--backend beam`,
runs the command again from the beginning on another machine
when its provider took the spot machine back
or the machine went away for a reason that is not the command's own.
With one named provider it starts again on that provider in another zone or region than the lost machine when the provider offers one,
putting the lost place last;
the option is refused on `--backend libvirt`,
`--backend utm`
and `--backend hyper-v`,
whose machines nobody takes away.
After a second machine is taken away the next machine is not spot,
unless `--rental spot` was asked,
and each new start prints one line naming the machine taken away,
its zone when known,
how long it ran and where the command runs now,
with the new machine's zone when known.

[Commands with examples](doc/commands-with-examples.md) shows the others,
and `mvm --help` lists them all.
What a place needs before its first machine,
such as a sign-in or a program,
is in [What each backend needs first](doc/what-each-backend-needs-first.md).

## Which spot providers are good or naughty

`mvm spot-providers` prints one line per provider whose spot machines this computer rented:
whether it is good or naughty now,
how many machines were kept and taken away over the last day and over all log lines,
when one was last taken away,
and for a naughty one the moment its window ends.
A provider is good again as soon as it lets a later machine end by itself.

```sh
# package/mvm/cli/README.md
mvm spot-providers
```

The log lives at `~/.local/share/mvm/spot-machine-log.jsonl`,
beside its older rotated file `~/.local/share/mvm/spot-machine-log.1.jsonl`.
Each line names the machine it recorded.
`MVM_SPOT_MACHINE_LOG_DIR` moves both files to another folder.
A torn or unknown line is skipped.
For tests,
`MVM_TEST_CLOCK_MS` fixes the moment the verdict is judged at,
in milliseconds since 1970.

## Where a machine can run

- `auto`:
  [picks one of the others](doc/the-auto-backend.md)
- On this computer:
  `podman` for [containers](doc/running-a-job-in-a-container.md)
  and `libvirt` for [virtual machines](doc/libvirt-machines.md)
- At Beam:
  `beam` for [virtual machines](doc/the-beam-backend.md)
  and `beam-container` for [containers](doc/running-a-job-in-a-container.md)
- At Google:
  `gcloud` for [virtual machines](doc/the-google-cloud-backend.md)
  and `gcloud-run` for [containers](doc/running-a-job-in-a-container.md)
- At Amazon:
  [`aws`](doc/the-aws-backend.md)
- At Hetzner:
  [`hetzner`](doc/the-hetzner-cloud-backend.md)
- At OVHcloud:
  [`ovh`](doc/the-ovhcloud-backend.md)
- On a Windows computer:
  `hyper-v` for [Windows and Linux machines](doc/windows-machines-on-hyper-v.md)
  and `windows-sandbox` for [a throwaway Windows desktop](doc/the-windows-computer-and-the-mac-as-hosts.md)
- On a Mac:
  `utm` for [Linux, macOS and Windows for Arm](doc/machines-on-the-mac.md)

[The backends and how one is named](doc/the-backends-and-how-one-is-named.md) compares them.

## Find out more

Making a machine:

- [Choosing a machine's size](doc/choosing-a-machines-size.md),
  and what it costs
- [The images and how they are baked](doc/the-images-and-how-they-are-baked.md):
  Ubuntu,
  CachyOS,
  Fedora,
  Alpine,
  Windows and ReactOS
- [Virtual machines inside a rented machine](doc/virtual-machines-inside-a-rented-machine.md)
- [A graphics card on a rented machine](doc/a-graphics-card-on-a-rented-machine.md)

A Google Cloud machine type with graphics cards built in is never chosen,
listed by `sizes` or priced unless `--needs-vm graphics-card` is asked for,
and it stays out even then while its price has no cards in it.

Working with it:

- [Running commands in a machine](doc/running-commands-in-a-machine.md)
- [Running a command on a pushed commit](doc/running-a-command-on-a-pushed-commit.md)
- [Moving files in and out of a machine](doc/moving-files-in-and-out-of-a-machine.md)
- [What a destroy leaves behind](doc/what-a-destroy-leaves-behind.md),
  and how to clear it

`mvm` itself:

- [Which copy of `mvm` a command runs](doc/which-copy-of-mvm-a-command-runs.md)
- [Host tools and the session daemon](doc/host-tools-and-the-session-daemon.md)
- [Scanning a branch before it is pushed](doc/scanning-a-branch-before-it-is-pushed.md)
- [Live tests that cost money](doc/live-tests-that-cost-money.md)
- [Every page](doc/),
  measurements and reasons included

## Work on this package

```sh
# run from the repository root
pants --no-pantsd export-codegen //package/mvm/cli:build
pants --no-pantsd export-codegen //package/mvm/cli:lint.types
pants --no-pantsd export-codegen //package/mvm/cli:test.unit
```

The unit tests rent nothing and reach no other computer.

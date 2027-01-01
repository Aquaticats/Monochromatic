# Usage

These examples name `libvirt`,
the local backend whose images,
console and guest agent they show;
see [Backends](the-backends-and-how-one-is-named.md) for the other places a machine can run.

```sh
# Create a new VM (downloads Ubuntu 26.04 LTS cloud image on first run)
mvm --backend libvirt create dev-01

# Create a VM with a different image
mvm --backend libvirt create --image fedora build-box
mvm --backend libvirt create --image alpine lightweight
mvm --backend libvirt create --image windows win-box
mvm --backend libvirt create --image windows-desktop desk-box
mvm --backend libvirt create --image reactos ros-box

# Give a Linux guest a screen, or take a Windows or ReactOS guest's away
mvm --backend libvirt create --screen on desktop-01

# Save a picture of a guest's screen
mvm --backend libvirt screenshot ros-box ros-box.png

# Run one command in a throwaway guest of another image
mvm --backend libvirt run --image reactos -- ver

# Connect to a running VM (auto-login serial console, Ctrl+] to disconnect)
mvm --backend libvirt shell dev-01

# List all managed VMs
mvm --backend libvirt list

# List only one round's own machines, and count the others without naming them
mvm --backend ovh list --prefix yd-

# See what a create would take, and what an hour of it costs, without making one
mvm --backend ovh sizes --vcpus 2 --memory 8

# Clone a VM (full disk copy, new hostname via cloud-init)
mvm --backend libvirt create --from dev-01 dev-02

# Create a VM with no network device at all (`--network user` is the default)
mvm --backend libvirt create --network none isolated

# Run a command in a throwaway VM that cannot reach any network
mvm --backend libvirt run --network none -- getent hosts example.com

# Destroy a VM and all its storage, its metadata and its shared folder
mvm --backend libvirt destroy dev-01

# End only one round's machines, or every machine with the explicit bypass
mvm --backend ovh destroy --all --prefix yd-
mvm --backend ovh destroy --all --no-enforce-one-round

# Name the folders under the vms directory that no machine of this backend is
# behind any more, and kept run-commit templates, and remove nothing
mvm --backend libvirt leftovers

# Remove one kept run-commit template that no machine uses
mvm --backend libvirt remove-template wt-0123456789ab
```

Or with Pants:

```sh
pants --no-pantsd run //package/mvm/cli:run -- --backend libvirt create dev-01
pants --no-pantsd run //package/mvm/cli:run -- --backend libvirt create --image fedora build-box
pants --no-pantsd run //package/mvm/cli:run -- --backend libvirt create --image windows win-box
```

`mvm create` and `mvm run` take `--network <mode>`,
which says what the guest's network is.
`user` is today's default and what a command that names no mode gets;
it gives the guest QEMU user-mode networking (SLIRP) for outbound internet access.
`none` defines the domain with no `<interface>` element at all,
so nothing inside the guest can reach a network;
the guest agent,
the serial console and the shared directory keep working,
because none of them uses the guest's network.
Writing `--network user` names the default and changes nothing.
The choice is the libvirt backend's alone:
a Hetzner or OVHcloud machine is an instance the provider starts with a network interface of its own,
so `create` and `run` refuse `--network none` there and name why,
rather than hand back a machine that reaches the network.
`mvm create --from` and `mvm run --from` refuse it too,
because a clone's definition is built from its source's disk and image with the user-mode device,
and a clone that quietly reached the network would be the hole the switch closes.

## Guest names and existing machines

Local names use the [same rules](../../guest-name/README.md) as [vmsync](../../../../package-paused/vmsync/cli/README.md).
Start with an ASCII letter or digit.
Subsequent characters may also be underscores or hyphens.
For example,
`dev_01` works locally and OVHcloud refuses the underscore.
A clone checks both its source and its destination against the selected provider's rules.

On libvirt a folder under `~/.local/share/mvm/vms/` already takes the name.
A create or clone stops before `qemu-img` can recreate or convert over that disk.
The refusal names the machine and the command `mvm --backend libvirt destroy <name>`.
Cloud checks depend on the provider.
OVHcloud checks its instance listing before creating a machine or cloning into that name.
The `auto` create checks the providers in the chain.
A provider may also reject a name during provisioning.

`mvm --backend libvirt leftovers` names folders with no domain behind them,
which a destroy of their name removes,
and kept run-commit templates,
which `mvm --backend libvirt remove-template <name>` removes,
and each line names that command.

Windows takes a new name at its next start,
so until then `hostname` in a new Windows guest can answer with the template's name
(`src/name-the-guest.ts`).

## Connecting to the new guest

The ready message includes the backend in the command you can run next.
For a standard Windows guest named `win-01`,
try `mvm --backend libvirt exec win-01 -- Get-Date`.
PowerShell runs through the guest agent.
The standard Windows image exposes a serial port without a login service,
so opening that port with `shell` gives no command prompt.
The Windows computer name changes at its next boot.
Use the mvm name from the ready message immediately.

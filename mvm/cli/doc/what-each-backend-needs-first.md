# What each backend needs first

## libvirt backend

- Linux only:
   depends on KVM,
   libvirt,
   and `virsh`,
   none of which are available on macOS or Windows
- KVM support (`/dev/kvm` must exist)
- `virsh` and `qemu-img` installed (`sudo dnf install libvirt qemu-img`),
  or the `org.virt_manager.virt-manager` Flatpak,
  whose `virsh` and `qemu-img` mvm uses when `virsh` is not on `PATH`
  (see [Host tools](host-tools-and-the-session-daemon.md))
- `systemd-run` from systemd,
  with which mvm starts the session daemon in a user unit of its own;
  without it,
  or when it cannot reach systemd's user manager,
  mvm lets `virsh` start the daemon the way it did before and warns
  (see [Session daemon](host-tools-and-the-session-daemon.md#session-daemon))
- `virtiofsd` is optional:
  without it VMs get no shared directory and files move through the guest agent
  (see [File transfer](moving-files-in-and-out-of-a-machine.md))
- `bsdtar` from libarchive (`sudo dnf install bsdtar`) for `--image reactos` only:
  it unpacks ReactOS's `.7z` boot CD and the guest agent's installer
  (see [ReactOS guests](the-images-and-how-they-are-baked.md#reactos-guests))

## beam backend

- The Beam CLI (`beam`) on `PATH`,
  or `MVM_BEAM_COMMAND` set to a JSON array naming it,
  for example `["beam"]`
- A Beam account and context that `beam` itself has configured;
  mvm runs the command and never reads Beam's configuration file or handles its credential
- No OpenSSH client is needed:
  the backend makes every machine with `--no-ssh` and moves files through `beam vm exec`,
  compressing large pushes and pulled chunks

`mvm shell` is refused on this backend because an interactive shell would need SSH,
and the machines carry no SSH service;
use `mvm --backend beam exec` for a command.

## gcloud backend

- The Google Cloud CLI (`gcloud`) on `PATH`,
   or `MVM_GCLOUD_COMMAND` set to a JSON array naming it,
   for example `["gcloud"]`
- An OpenSSH client with `ssh-keygen` for the backend's host keypair,
   or `MVM_GCLOUD_DATA_DIR` naming a folder `ssh-keygen` may write to
- An existing `gcloud` login and configured project,
   or `MVM_GCLOUD_PROJECT` naming the project id;
   mvm reads the project from `gcloud`'s active configuration and its access token from `gcloud`'s own token database,
   as [The Google Cloud backend](the-google-cloud-backend.md) says
- Cross-platform:
   no local hypervisor required

## hetzner backend

- `HCLOUD_TOKEN` set to a Hetzner Cloud API token (read/write),
   in the environment or in the monorepo-root SOPS-encrypted `.env.local.json`,
   which mvm reads itself through `@monochromatic-dev/env-local-json-core`
   when the environment lacks it
- An OpenSSH client (`ssh`,
   `scp`) version 9.0 or newer on the host running mvm
- Cross-platform:
   no local hypervisor required

## ovh backend

- The five names from [Making the keys](the-ovhcloud-backend.md#making-the-keys) set
  (`OVH_ENDPOINT`,
   `OVH_APPLICATION_KEY`,
   `OVH_APPLICATION_SECRET`,
   `OVH_CONSUMER_KEY`,
   `MVM_OVH_PROJECT_ID`),
   in the environment or in the monorepo-root SOPS-encrypted `.env.local.json`,
   which mvm reads itself through `@monochromatic-dev/env-local-json-core`
   when the environment lacks them
- An OpenSSH client (`ssh`,
   `scp` and `ssh-keygen`) version 9.0 or newer on the host running mvm,
   with a data directory its `ssh-keygen` may write to:
   see [Keypair storage](the-ovhcloud-backend.md#keypair-storage)
- A Public Cloud project used for nothing else,
   recommended in [The project](the-ovhcloud-backend.md#the-project)
- Cross-platform:
   no local hypervisor required

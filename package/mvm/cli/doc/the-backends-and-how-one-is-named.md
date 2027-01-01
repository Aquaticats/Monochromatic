# The backends and how one is named

mvm selects a backend per invocation with `--backend <kind>` (or the `MVM_BACKEND` env var),
and every command that needs a backend must name one.
There is no default:
a command that names neither is refused before any backend is asked anything,
with the words

```text
no backend named: mvm drives auto, aws, beam, beam-container, gcloud, gcloud-run, hetzner, hyper-v, libvirt, ovh, podman, utm, windows-sandbox, and MVM_BACKEND or --backend must name one of those
```

The owner's answer of 2026-11-28 refused to let a guest start by omission
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"The guest recipe refuses to start when no backend is named"),
and the command follows the same rule as its recipe:
neither a local guest nor a rented machine starts because a word was left out.
Commands that ask nothing of a backend keep working without one:
`mvm --help`,
`mvm <subcommand> --help`,
and the usage error a malformed command line gets.

So an example to copy for making a guest names the backend:

```sh
# package/mvm/cli: the backend, named on the command line
mvm --backend auto create dev-01
```

[Commands with examples](commands-with-examples.md) names `libvirt`,
because its subject is the local backend's images,
serial console and guest agent.

- aws:
  AWS machines provisioned through the `aws` command.
  `create`,
  `exec`,
  `push`,
  `pull`,
  `list`,
  `destroy`,
  `leftovers`,
  `sizes` and `run-commit` are built,
  and it spends real money:
  see [The AWS backend](the-aws-backend.md).
- beam:
   Beam virtual machines provisioned through the `beam` command.
   Runs on any platform;
   asks for spot capacity first and falls back to a tier that cannot be interrupted,
   and spends real money.
- beam-container:
   Beam container sandboxes provisioned through `beam container`.
   Runs on any platform;
   never makes a VM-backed sandbox;
   spends real money per running second.
   Its `run-commit` starts a fresh sandbox from Beam's default Ubuntu image,
   passes on the sandbox's pinned vCPUs and memory,
   streams the command's own output as it arrives,
   ends with the command's exit code and removes the sandbox.
- gcloud:
   Google Compute Engine virtual machines driven through the `gcloud` command.
   Runs on any platform;
   uses the existing `gcloud` login,
   asks for spot first with standard on capacity refusal,
   moves to the next priced option when one family's regional quota is full,
   leaving out the other options of that family in that region asking at least as many processors for the pass,
   names the option it asks next or says none is left in the pass,
   waits for room when a pass makes no machine and at least one option was refused for a quota,
   and refuses at once at `--quota-wait-seconds 0` or when no option refused for a quota,
   runs an IAP tunnel,
   gives each machine an address of its own for its downloads and spends real money.
- gcloud-run:
   Google Cloud Run jobs driven through the `gcloud` command.
   Runs on any platform;
   uses the existing `gcloud` login;
   a job is deployed,
   executed per command and deleted,
   billed per second with a one-minute minimum per execution.
- podman:
   local Podman containers on this workstation.
   Linux only;
   costs nothing by the hour.
- **podman**,
   **beam-container** and **gcloud-run** are the container routes;
   `beam`,
   `gcloud`,
   `libvirt`,
   `hetzner` and `ovh` are the virtual-machine routes.
- libvirt:
   local QEMU/KVM virtual machines.
   Linux only;
   its `run-commit` boots its guest from the worktree's qcow2 template under `~/.local/share/mvm/run-commit/`.
- auto:
   the virtual provider that runs a job on the cheapest offer that meets its declared needs,
   across the hosts that offer one.
   A job that declares no need runs in this workstation's Podman while the `LXO` threshold admits it,
   then on the cheapest offer,
   container or virtual machine
   ([What a container may cost](running-a-job-in-a-container.md#what-a-container-may-cost)).
   A job that declares a need only a virtual machine meets
   (`--needs-vm own-kernel`,
   `kernel-modules`,
   `kvm`,
   `nested-podman` or `container-kernel-missing-system-call`) runs only on virtual machines:
   this workstation's libvirt while `LXO` admits it,
   then Beam,
   Google Cloud Compute Engine and Amazon EC2 machines in every region,
   ordered by hourly price
   (spot before standard where spot is cheaper);
   no container is ever tried for it,
   and Beam is left out when the need is `kvm`,
   which its machines cannot meet.
   A capacity or quota refusal moves to the next offer;
   this workstation is the last offer when only its load passed it over,
   and the all-full notification fires only when every offer,
   this workstation included,
   refused.
   Runs on any platform;
   records which provider each machine went to in `~/.local/share/mvm/provider-records/<name>.json`
   (moved by `MVM_PROVIDER_RECORDS_DIR`),
   names the provider,
   price,
   region and price-list read date in its answer and its listing,
   and sweeps every provider of both kinds on destroy and cleanup.
   Its `run-commit` runs the shared preflight once and then tries the same order:
   this workstation's Podman first while `LXO` admits it for a container job,
   then the cheapest offer,
   Beam's container sandbox or a virtual machine,
   which keeps no prepared state for such a job,
   or this workstation's libvirt first while `LXO` admits it for a virtual-machine job,
   then the cheapest Beam,
   Google Cloud and Amazon virtual-machine offer;
   Google Cloud Run jobs are passed over with the reason that a job has no
   standing filesystem between executions and refuses file push and pull;
   the refusal names every offer passed over and suggests `--needs-vm` when the job needs a virtual machine;
   when the providers are full it waits for whichever has room first
   ([A full provider](the-auto-backend.md#a-full-provider-and-run-commit));
   it records the provider that ran the ephemeral machine and names it in the answer.
   `--needs-vm` keeps a `run-commit` job on virtual machines.
   Amazon is asked like the other places:
   its offers come from the same size listing `sizes` reads
   (sizes,
   spot prices and the account limit),
   each with its hourly price,
   and are ordered with Beam's and Google Cloud's by price.
   A missing or ended Amazon sign-in leaves Amazon out with one line in the log,
   and nothing fails because of it;
   a refusal there moves to the next offer as anywhere else.
   Amazon keeps no template between runs,
   so each run prepares a fresh machine from scratch;
   each Amazon offer line says so,
   and a measured setup of an 8-vCPU machine took 378 s.
- hetzner:
   Hetzner Cloud servers provisioned over the HTTP API.
   Runs on any platform;
   provisions real,
   billed servers.
- ovh:
   OVHcloud Public Cloud instances provisioned over the HTTP API.
   Runs on any platform;
   provisions real,
   billed instances,
   metered by the second.
- hyper-v:
   Windows and Linux virtual machines on a Windows computer reached over SSH:
   see [Windows machines on Hyper-V](windows-machines-on-hyper-v.md).
- windows-sandbox:
   Windows Sandbox on a Windows computer reached over SSH:
   see [The Windows computer and the Mac as hosts](the-windows-computer-and-the-mac-as-hosts.md).
- utm:
   Linux,
   macOS and Windows for Arm machines on a Mac reached over SSH:
   see [Machines on the Mac](machines-on-the-mac.md).

Under `auto` the provider record routes follow-up commands (`exec`,
`push`,
`pull`,
`shell`,
`list`,
`destroy`,
etc.) to the machine create landed on,
and callers still name `auto` on every call.
A concrete backend keeps no record,
so pass the same `--backend` to follow-up commands that you used to create the VM on `libvirt`,
`beam`,
`gcloud`,
`hetzner` or `ovh`,
or the container on `podman`,
`beam-container` or `gcloud-run`.
The two container routes that need a provider identifier store it in
`~/.local/share/mvm/container-routes/<route>/<name>.json`
(moved by `MVM_CONTAINER_ROUTES_DIR`).

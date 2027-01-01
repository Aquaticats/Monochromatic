# Hetzner Cloud backend

Select it per command with `--backend hetzner` (or `export MVM_BACKEND=hetzner` in bash,
zsh and fish,
or `$env:MVM_BACKEND = 'hetzner'` in pwsh).
It provisions real,
billed Hetzner servers,
so an `HCLOUD_TOKEN` must be available in the environment or the repository's encrypted `.env.local.json`.

Store `HCLOUD_TOKEN` through `pants --no-pantsd export-codegen //:secrets.edit`.
mvm reads it from the environment first and,
when that lacks it,
from `.env.local.json` through `@monochromatic-dev/env-local-json-core`,
keeping a store value out of `process.env` and out of child processes.

```sh
# Create a server (defaults: cheapest non-deprecated type, locations fsn1,nbg1,hel1)
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner create dev-01

# Pick a server type and location series (first available wins)
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner create big --server-type cpx41 --location ash,hil

# Run a command (over SSH), copy files (over SCP), open a shell, then destroy
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner exec dev-01 -- uname -a
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner push dev-01 ./setup.sh /root/setup.sh
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner shell dev-01
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner destroy dev-01

# Ask for at least two vCPUs and 4 GB of memory; the smallest type that fits wins
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner create --vcpus 2 --memory 4 build-box

# List or destroy every mvm-managed server (scoped by the mvm=true label)
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner list
pants --no-pantsd run //package/mvm/cli:run -- --backend hetzner destroy --all --no-enforce-one-round
```

`destroy` returns only once the action Hetzner answered the delete with has reported the server gone.
Hetzner answers `DELETE /servers/{id}` with an action (`delete_server`),
the server leaves the account when a read of `GET /actions/{id}` reports `success`,
and that action is what the wait reads,
never the project's listing.
`destroy` reads the action every second and says each status once,
`destroy --all --no-enforce-one-round` sends every delete before it waits for any of them,
and the wait gives up after five minutes with an error that names the machine,
its action and the status that action last reported,
and prints `mvm --backend hetzner list` and `mvm --backend hetzner destroy <name>`.
An action that reports `error` ends the destroy at once with Hetzner's own message.
The folder this host kept under the machine's name is removed after the wait,
never before,
so a destroy whose action failed or never finished leaves it where a person can find it.
No Hetzner delete has been timed here;
the bound rests on the same five minutes this backend already gives any action it waits on,
and its source is beside the value in `src/backend/hetzner/delete-wait.ts`.

Notes:

- **Images** map distro shorthands (`ubuntu`,
   `debian`,
   `fedora`,
   `rocky`,
  `centos`,
   `alma`) to the newest non-deprecated Hetzner system image of that flavor;
   an unrecognised value is passed through as a literal Hetzner image slug.
   `alpine`,
   `windows` and `windows-desktop` are not offered by Hetzner.
- Server types:
   without `--server-type`,
  the smallest type that is not deprecated,
  is sold with shared virtual CPUs,
  and has at least the asked cores and memory wins.
   A create that writes neither `--vcpus` nor `--memory` is given the default floors of 4 vCPUs and 8 GiB,
  and the smallest type that meets them wins.
   A clone that names no type takes the cheapest type of the snapshot's architecture that meets the same floors;
  see [Choosing a machine's size](choosing-a-machines-size.md#on-the-hetzner-backend).
   A clone refuses `--server-type`,
  because its disk is the snapshot's,
  and its architecture is the snapshot's own,
  and the refusal names `MVM_HCLOUD_SERVER_TYPE`,
  the word that names a clone's type.
- Location fallback:
   `--location` (or `MVM_HCLOUD_LOCATIONS`) is an ordered list;
   mvm advances to the next location when one is out of stock
  (HTTP 412 `resource_unavailable`).
- Cost:
   every operation provisions or holds billed resources.
   An ephemeral `run`,
   or a crash between create and destroy,
   can leave an orphan;
   sweep with `--backend hetzner destroy --all --no-enforce-one-round` (or `list` to inspect).
   Tunables:
  `MVM_HCLOUD_SERVER_TYPE`,
   `MVM_HCLOUD_LOCATIONS`.
- Differences from libvirt:
   `exec`/`shell` run over SSH (not the guest agent);
   `push`/`pull` use SCP with a real absolute remote path (not a virtiofs filename);
   `clone` snapshots the source live (it is not shut down),
  boots the cheapest type of the snapshot's architecture that meets the default floors of 4 vCPUs and 8 GiB,
  or the type `MVM_HCLOUD_SERVER_TYPE` names,
  and the intermediate snapshot is deleted once the destination boots;
   host keys are not persisted because Hetzner recycles public IPv4.
- No persistent backend record:
   pass the same `--backend hetzner` to follow-up commands as you used to create the VM.

A live,
billed integration test lives at `src/backend/hetzner/provision.expensive.unit.test.ts`.
It is excluded from `test:unit` (the `.expensive.` marker) and makes a server only with `MVM_HETZNER_LIVE_TEST=1`
and when `HCLOUD_TOKEN` is set in the environment or `.env.local.json`;
without either the test fails,
as [every live billed test](live-tests-that-cost-money.md) does:

```sh
pants --no-pantsd export-codegen //package/mvm/cli:test.hetzner
```

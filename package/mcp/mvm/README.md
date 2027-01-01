# @monochromatic-dev/mcp-mvm

MCP server that exposes [mvm](../../mvm/cli/) VM management operations to AI agents over stdio.

## Tools

- list_vms:
   lists managed VMs with their current state;
   an optional `host` names the host alias a host backend asks.
   When part of the inventory is unavailable,
   the tool returns the readable rows with `isError: true`.
   A missing name in that response does not prove the machine is gone.
- leftovers_vms:
   names what a backend left behind and removes nothing;
   an optional `host` names the host alias a host backend asks.
- create_vm:
   creates and starts a new machine:
   a container unless `needs_vm` declares a need only a virtual machine meets,
   with `needs_vm` one of `own-kernel`,
   `kernel-modules`,
   `kvm`,
   `nested-podman` or `container-kernel-missing-system-call`;
   under `auto` the cheapest offer wins,
   and a job without a need may get a virtual machine where one costs less than every container
   (image plus,
   for hetzner,
   `server_type`/`location`),
   with optional `vcpus` and `memory` floors that each backend sizes as the CLI's `--vcpus` and `--memory` do:
   exactly those on libvirt,
   the smallest server type that fits on hetzner,
   and the cheapest size that fits on ovh,
   or the smallest numbers when no hourly price can be read.
   On gcloud it takes the cheapest fitting machine type by the spot or standard
   rate read from Google Cloud's Cloud Billing Catalog price list at the choice,
   and under `auto` the virtual provider tries this workstation
   first while its room allows it and then asks the fitting offers,
   cheapest first:
   for a job that needs no virtual machine containers and virtual machines alike,
   a container before a machine of the same price,
   and for a job that needs one the virtual machines that meet the need,
   moving to the next offer
   after a capacity or quota refusal and naming every choice's price,
   region and price-list read date,
   and tries this workstation again at the end if only its load sent the job away.
   A call that writes neither floor is given the default floors of 4 vCPUs and 8 GiB on every backend,
   except a libvirt `reactos` guest,
   which is given 3 GiB because its devices reach no memory above 4 GiB,
   and the answer names the floors as the default's and what the machine costs.
   `from` clones an existing VM and keeps its size,
   so a floor beside `from` is refused,
   and `server_type` beside `from` is refused too:
   a clone boots its source machine's own disk,
   and cannot be made at another size,
   so the refusal names `MVM_OVH_FLAVOR` on OVHcloud,
   and `MVM_HCLOUD_SERVER_TYPE` on Hetzner,
   the two words a clone's size can be named by,
   because this tool's caller may select either backend.
   `from` likewise refuses `image`,
   because a clone boots its source machine's own disk,
   and `location`,
   because a clone carries no location of its own:
   on OVHcloud it is made in its source's region,
   and on Hetzner `MVM_HCLOUD_LOCATIONS` names the locations or the backend uses its defaults.
   A creation that no size fits refuses naming `server_type`,
   and the backend's own variable,
   which are the ways this tool has;
   `run_in_vm` takes no size word at all,
   so its refusal names the variable alone.
   The answer names the size the machine was made with,
   in the line the CLI prints for the same create,
   because a caller that never sees that line would otherwise learn only that something was created.
   `network` says what the guest's network is:
   `user` is the default,
   QEMU user-mode networking (SLIRP) for outbound internet access;
   `none` gives the guest no network device at all,
   so nothing inside it can reach a network while the exec channel,
   the serial console and the file share keep working.
   `none` is refused on hetzner and ovh,
   whose machines are instances the provider starts with a network interface;
   it is refused beside `from` too,
   whose clone is defined with the user-mode interface.
   `screen` (`on` or `off`) gives the guest a screen or takes it away;
   a Windows or ReactOS guest gets one and a Linux guest none when it is left out,
   `off` is refused for a ReactOS guest,
   which needs its screen for its agent to answer,
   it is refused beside `from`,
   whose clone keeps its source's setting,
   and `on` is refused on hetzner and ovh.
   `image: reactos` makes a guest of ReactOS's newest nightly build on libvirt,
   baking its template first when that build has none here,
   and the answer names the build and any note the choice of template left,
   such as a build that failed before or a build list that could not be read
   (see [ReactOS guests](../../mvm/cli/doc/the-images-and-how-they-are-baked.md#reactos-guests)).
- destroy_vm:
   force-stops and deletes a VM by name,
   or the machines of one round when `all` is true and `prefix` names that round.
   Exactly one of the two:
   a call carrying both is refused before any backend is resolved.
   A bare `all: true` ends nothing,
   names every machine that stands and names both ways on:
   `prefix` for one round's machines,
   or `no_enforce_one_round: true` to end every managed VM on purpose.
   A sweep with `prefix` goes on past a failed machine and past an incomplete listing,
   then fails naming every machine that may still stand and every listing it could not read;
   a prefix matching nothing still fails when a listing was incomplete.
   What one name ends is the selected backend's own reading of it:
   on OVHcloud every instance the project's listing holds under that name ends,
   so a name two machines carry ends both and frees the name,
   while on libvirt and Hetzner the one machine of that name ends.
   The identifier reading of `destroy --by id` is the CLI's alone:
   this tool takes no provider identifier,
   and a caller that needs one ends the machines of the name instead
- exec_in_vm:
   runs a shell command inside a running VM (guest agent for libvirt,
   SSH for hetzner);
   in a ReactOS guest the command runs as a line of a batch file under `cmd.exe`,
   so a literal percent sign is written twice
- list_sizes:
   what a create with the same arguments would take,
   and what an hour of it costs,
   without creating anything.
   Mirrors the CLI's `mvm sizes`:
   on aws the offered instance types ordered cheapest first by the hour,
   spot and on-demand alike,
   on libvirt the exact numbers a guest is allocated,
   on hetzner the server types that fit ordered by their own hourly price with the smallest marked,
   on ovh the sizes that fit ordered cheapest first by the whole hour
   OVHcloud bills with the one a create would take marked,
   on gcloud the offered machine types ordered cheapest first by the spot rate from Google Cloud's price list,
   and on auto the priced Beam and Google Cloud offers ordered cheapest first with each price,
   region and read date named.
   Called with neither floor it prints what the default floors of 4 vCPUs and 8 GiB select,
   and its header says the floors are the default's and not the caller's
- run_in_vm:
   creates an ephemeral VM,
   runs a shell command in it,
   then destroys it;
   takes the same `vcpus`,
   `memory`,
   `from`,
   `network`,
   `image` and `screen` arguments as `create_vm`,
   so `network: none` runs the command in a guest with no network device at all,
   and `none` beside `from` is refused the same way;
   the answer names the machine's size and notes,
   such as commands that are not root there,
   above the command's output
- screenshot_vm:
   saves a PNG of a libvirt guest's screen and returns the picture,
   to `file` on the host,
   or when that is left out to `screenshot.png` in the guest's own folder,
   replaced by each call and removed with the guest;
   it refuses a guest made without a screen
- **push_to_vm**,
   **pull_from_vm**,
   **update_templates**:
   file transfer,
   and image refresh;
   on gcloud a path below `/root` is written or read as root,
   the same two ways the CLI uses

Every tool requires a `backend` argument (`aws`,
`beam`,
`beam-container`,
`gcloud`,
`gcloud-run`,
`hetzner`,
`libvirt`,
`auto`,
`ovh`,
or `podman`).
There is no default,
and a call that names none is refused before any backend is resolved:
neither a local guest nor a rented machine starts by omission,
which is the rule the owner's answer of 2026-11-28 set for the guest recipe
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"The guest recipe refuses to start when no backend is named").
The argument is the only thing that may name a backend here:
the `MVM_BACKEND` variable a server process inherits is not a caller's decision,
so a call that leaned on it would make a machine on a backend its transcript never named.
The refusal names the argument and every kind there is:

```text
no backend named: every mvm tool call names one with its `backend` argument, one of auto, aws, beam, beam-container, gcloud, gcloud-run, hetzner, libvirt, ovh, podman
```

The advertised schema lists `backend` as required,
so a client that validates locally refuses such a call too.
It mirrors the CLI's `--backend` selection,
which also has no default.
Under `auto` the provider record routes each follow-up call to the machine create landed on,
and callers still name `auto` on every call.
A concrete backend keeps no record,
so pass the same `backend` to follow-up tool calls that you used in `create_vm`.
Under `auto` the virtual provider records the provider each create landed on,
names it in its answer and its listing,
and sweeps all three providers on destroy and cleanup;
a create tries this workstation first while its room allows it,
then every fitting cloud offer of the kind the job needs by hourly price,
and this workstation again at the end if only its load sent the job away:
containers unless `needs_vm` declares a need only a virtual machine meets.
Under `gcloud` the server carries the full backend:
list,
create,
clone,
destroy,
exec,
run,
push,
pull,
update,
sizes and folder leftovers,
all with the same `backend` argument on every follow-up call.

## Backends

- aws:
   AWS through the `aws` command;
   any platform;
   only `sizes` is built,
   listing the machines a request may get and their hourly prices.
- beam:
   Beam machines provisioned through the `beam` command;
   any platform,
   spot first with shared and performance on capacity refusal.
   Its published tier prices are read from `https://www.beam.cloud/pricing.md`
   or a dated copy refreshed daily;
   `MVM_PRICE_LISTS_DIR` moves that copy.
- gcloud:
   Google Compute Engine through the `gcloud` command;
   any platform,
   using the existing `gcloud` login,
   spot first with standard on capacity refusal,
   quota wait and refusal,
   IAP with Cloud NAT by default.
   Its Compute Engine prices are read from the Cloud Billing Catalog API or a dated copy refreshed daily;
   `MVM_PRICE_LISTS_DIR` moves that copy.
   Tunables:
   `MVM_GCLOUD_PROJECT`,
   `MVM_GCLOUD_ZONES`,
   `MVM_GCLOUD_MACHINE_TYPE`,
   `MVM_GCLOUD_NETWORK`,
   `MVM_GCLOUD_COMMAND`,
   `MVM_GCLOUD_DATA_DIR`.
- auto:
   the virtual provider that tries this workstation first while its room admits the work,
   then every fitting offer in every region by the prices of each provider's own list,
   the cheapest first,
   container or virtual machine,
   and virtual machines alone for a job that declares a need for one;
   a capacity or quota refusal moves to the next offer,
   and this workstation is tried again at the end if only its load sent the job away;
   and the all-full notification fires only when every offer refused.
- libvirt:
   local QEMU/KVM.
   Linux only.
   Its `run-commit` keeps one qcow2 template per worktree under `~/.local/share/mvm/run-commit/`,
   named with the worktree's folder or branch words and a short hash,
   and `--prefix` takes words saying the work,
   and `leftovers` names the kept templates while `destroy --all --no-enforce-one-round` reports them rather than deleting a warm cache;
   the CLI's `mvm --backend libvirt remove-template <name>` removes one that no machine uses.
- podman:
   local Podman containers on this workstation.
   Linux only;
   costs nothing by the hour.
- beam-container:
   Beam container sandboxes provisioned through `beam container`;
   spends real money per running second.
- gcloud-run:
   Google Cloud Run jobs driven through the `gcloud` command;
   billed per second with a one-minute minimum per execution.
- hetzner:
   Hetzner Cloud over the HTTP API;
   requires `HCLOUD_TOKEN` and an OpenSSH 9.0+ client.
   Provisions real,
   billed servers.
   Tunables:
  `MVM_HCLOUD_SERVER_TYPE`,
   `MVM_HCLOUD_LOCATIONS` (ordered fallback list).

## Tests

The package's own suites never reach a backend.
`src/tool-handlers.unit.test.ts` replaces the registry entry of every kind the CLI registers with one inert stand-in,
and `src/index.unit.test.ts` names a kind nothing answers to.
Every kind is replaced rather than only the one the cases name,
because a handler call that reached a kind left real would be a call into the machine the suite runs on:
on 2026-11-28 a run of these cases from a branch whose resolver still answered a default for an
unnamed backend started a real libvirt template build on the project's own host.

`src/index.unit.test.ts` captures the spawned bin's stderr:
the closed-stdin lifecycle run must print nothing,
and an exchange allows only tagged logger records,
so a bare shutdown error fails the test.

## Usage

Build the server,
then register the built bin by absolute path:

```sh
pants --no-pantsd export-codegen //package/mcp/mvm:build
claude mcp add --scope user mvm -- node /path/to/package/mcp/mvm/dist/final/node/index.mjs
```

Registering it by hand instead produces the same entry:

```json
{
  "mcpServers": {
    "mvm": {
      "type": "stdio",
      "command": "node",
      "args": ["/path/to/package/mcp/mvm/dist/final/node/index.mjs"]
    }
  }
}
```

Point the path at the built entry,
not at `src/index.ts` directly:
in this checkout the built entry is a launcher that runs the source beside it,
while an installed package carries only its built copy and a source path outside the workspace
finds no workspace packages.
A registration whose path no longer resolves fails as `CONNECTION_CLOSED`,
because the process exits before writing a JSON-RPC frame;
`claude mcp get mvm` reports the path it actually tried.

A running server keeps the code it started with:
it loads every backend before its first answer,
so a change of the source beside it never mixes into it.
Reconnect the server (`/mcp` in Claude Code) to run the newer code.

## Tasks that read the built copy

All three of this package's unit test files read `dist/final/node`,
through `exports-for-built-artifact-tests.mjs` or the built bin:
`response.unit.test.ts` and `tool-handlers.unit.test.ts` import the first,
and `index.unit.test.ts` spawns the second.
A test task builds nothing:
`test.unit` declares no build step,
unit tests import the built `dist`,
and `//:buildAndTest` builds and then tests
(`.agents/skills/testing-practices/SKILL.md`,
section "Test framework").
A caller that needs a fresh copy runs `pants --no-pantsd export-codegen //package/mcp/mvm:build` before `test.unit`.
The lint readers keep the build that writes that copy:
`lint:oxlint` and `format:oxlint` depend on `build.js.node`,
and `lint` runs its steps one after the other rather than through the shared fanout template,
so one reader never writes `dist` while the other reads it.
`lint:types` builds nothing,
and `buildAndLint.types` depends on `build`.
Without a fresh copy a worktree whose `dist` is older than its sources fails on files the branch never touched:
on 2026-11-29,
a worktree made from `main` failed `lint:types` with
`error TS2305: Module '"../dist/final/node/exports-for-built-artifact-tests.mjs"' has no exported member 'sizesTool'`
and exited 0 once the package had been built (issue 6707).

This package reads no built copy of `package/mvm/cli`:
its three references to `@monochromatic-dev/mvm-cli` all name that package's `/ts` subpath,
which is its TypeScript source,
and the built bundles import no workspace package by name.
So no build of that package is declared,
and a change to its source alone never needs one here.

## Protocol

Serves MCP revision **2026-07-28** and only that revision,
through [`@monochromatic-dev/mcp-stdio`](../stdio/).
Clients that open with the removed `initialize` handshake are not served;
see that package's README for what the revision changed.

## Requirements

- libvirt backend:
   libvirt/QEMU with a user session connection (`qemu:///session`);
   Linux only.
- hetzner backend:
   `HCLOUD_TOKEN` plus an OpenSSH 9.0+ client;
   runs on any platform.

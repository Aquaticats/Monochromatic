# What a baked dev-tools template on Beam is and what it costs

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-23,
and its report cites no owner acceptance.
What is done:
the provider-neutral rules in `package/mvm/cli/src/backend/stored-cloud-images/`
decide which stored template a create may use,
what is expired,
one bake per backend at a time,
and what a failed or interrupted bake removes;
the Beam backend lists,
ages,
removes and bakes its own templates,
boots one when the rules allow it,
starts a detached `systemd-run --user` unit baking a fresh one beside the create
when none is usable,
and `mvm --backend beam remove-image` removes one named dev-tools template.
What is checked:
the unit tests in `package/mvm/cli/src/backend/beam/beam-stored-image.unit.test.ts` and
`package/mvm/cli/src/backend/beam/beam-stored-image-bake.unit.test.ts`,
the package's build and `lint.types`,
and the Beam pages cited under "What Beam's pages say",
read on 2026-12-23 through the web fetch tool.
The coordinating session ran the whole life of a template on Beam on the same day;
see "The live run".
What is open:
no template has reached 24 hours on Beam yet,
so the removal of an expired one is covered by tests only.
`beam-container` was researched and not changed;
see "Whether `beam-container` can start from our own image".

## The rules, and where they live

`package/mvm/cli/src/backend/stored-cloud-images/stored-image-lifetime.ts` holds `STORED_IMAGE_LIFETIME_MS` (24 hours,
the owner's decision of 2026-12-23 in `doc/planning/mvm-default-images-carry-the-repositorys-dev-tools.md`,
section "In a cloud,
an image lives for 24 hours"),
`storedImagesAt({ images, nowMs })` and `storedImageAgeWords({ image, nowMs })`.
A template made by mvm is usable while it is under 24 hours old;
at exactly 24 hours it counts as expired and no create uses it.
Of the fresh templates the newest of this checkout's recipe digest is chosen when one stands,
else the newest fresh template of any recipe.
Booting a template whose digest differs from this checkout's recipe starts one bake beside the create or run,
and one with no `chromapm.lock.json` boots the newest fresh template and starts no bake.
The digest compared is the one the Beam bake writes:
the recipe from this checkout's lock,
with no virtualization tools added.
Every rule takes `nowMs` as an argument,
so a test moves time.
A template without mvm's dev-tools prefix is never chosen,
aged or removed by these dev-tools rules;
a worktree `run-commit` template expires 24 hours after it was made and the next `run-commit` at Beam removes it beside its work.

`stored-image-bake-lock.ts` holds `claimStoredImageBake`:
one lock file per backend under the backend's data directory,
claimed by an exclusive create (`O_EXCL`),
and reclaimed only when the process that took it is gone.

`stored-image-bake-cleanup.ts` holds `storedImageBakeRemovals`:
a completed bake keeps its template and removes only the temporary machine;
a failed or interrupted bake also removes the template it may have made.
Beam keeps no separate disk resource,
so the disk step is skipped.

## The name and the description

Beam VM and template names must begin with a lowercase letter and contain at most 24 lowercase letters,
digits or hyphens
(`https://docs.beam.cloud/v2/vm/configuration.md`,
section "Names and IDs",
read 2026-12-23).
An mvm dev-tools template is named `mvm-dt-<8 base-36 made-at milliseconds>-<8 digest characters>`,
24 characters in all,
for example `mvm-dt-mxzqzqzw-01234567`.
The temporary bake machine is named `mvm-bake-<8 digest characters>-<6 base-36 seconds>`,
also 24 characters.
The full recipe digest and the ISO made-at time travel in the template description Beam stores,
as `mvm dev-tools template made at <ISO time> from recipe digest <full digest>`.
The name alone still gives a reader the made-at time and the first eight
digest characters when a listing omits the description.

## The life of a template, step by step

1. A create finds no usable stored dev-tools template
   (none stored,
   every one 24 hours old or older,
   or the listing unreadable),
   or finds the newest fresh template of another recipe than this checkout's:
   it boots Beam's plain Ubuntu 24.04 image when none is usable,
   or that newest stored template when one stands,
   prints one line saying why,
   and starts a bake beside itself.
2. The bake is started with `systemd-run --user --unit=mvm-beam-stored-image-bake --collect --expand-environment=no`
   followed by this Node executable and `mvm --backend beam bake-stored-image`,
   with the create's environment keys and the repository root passed by `--setenv=`.
   The start is spawned detached,
   so it outlives a create that runs inside a guarded `systemd-run --scope`.
   The create waits at most 300 ms to hear whether the unit started
   and never for the bake.
   Without `systemd-run` on `PATH`,
   or when the user service manager refuses the unit,
   the create prints why no bake was started and goes on.
3. The bake claims the backend's lock file
   (`stored-image-bake-beam.lock` under the backend's data directory,
   `MVM_BEAM_DATA_DIR` when set);
   a second bake that meets it answers `already-running` and does nothing.
4. The bake reads the recipe from the repository root
   (`devToolsRecipeOf({ root })`) and computes its digest.
   When the newest fresh stored template already carries that digest,
   the bake logs one line saying no bake is needed and ends at once,
   making no machine.
5. It makes one small spot machine named `mvm-bake-<digest8>-<time6>`
   (2 vCPUs,
   4 GiB,
   spot,
   `--no-desktop`,
   `--no-ssh`,
   paused after its idle limit and auto-resumed like every Beam machine),
   from Beam's default Ubuntu 24.04 image.
6. It runs the recipe as root inside the guest through `beam vm exec`.
7. It runs the recipe's `machineTracesRemovalScript()` as root inside the guest,
   clearing machine identity,
   SSH host keys,
   cloud-init state and logs,
   shell histories,
   authorized keys and pending writes before the template is saved.
8. It saves the machine's root as a private Beam template:
   `beam vm template create <machine> <template name> --description <text>`.
9. It removes the temporary machine (`beam vm rm`) and confirms it left Beam's listing,
   then releases the lock.
10. A failure at any step,
    or an interrupt signal,
    removes what the bake made:
    the template if the template step was reached,
    then the temporary machine,
    and releases the lock.
    A template or machine Beam no longer holds counts as already removed.

## What a create does and what it pays

- A create with no `--image`,
  `--image ubuntu`,
  a run and every virtual-provider Beam offer reads Beam's templates once with `beam vm template list`
  before the first create attempt.
  The read has the backend's 60-second listing bound
  (`BEAM_TEMPLATE_LIST_TIMEOUT_MS`).
- When the newest fresh dev-tools template of this checkout's recipe stands,
  the create passes `--template <name>` instead of `--image` and starts no bake.
- When only another recipe's fresh template stands,
  the create boots that newest one,
  prints one line saying it was made from another recipe,
  and starts one bake beside itself.
  A fresh template of another recipe is never removed by the sweep,
  so two checkouts with different recipes each keep their own template and start one bake between them,
  not one per turn.
  Beam's create options allow only one of `--image`,
  `--image-id`,
  `--dockerfile` and `--template`
  (`https://docs.beam.cloud/v2/vm/cli.md`,
  section "Create",
  read 2026-12-23),
  and a template inherits its saved settings unless overridden.
- When no usable template stands,
  the create prints one line saying why,
  starts the bake beside itself (a detached spawn that returns at once),
  and boots Beam's plain Ubuntu image.
- An unreadable template listing falls back to the plain image with a line naming the reason.
- A create Beam refuses on the stored template prints that reason,
  removes any machine the refused attempt left,
  and retries the same tier on the plain image;
  it then starts one bake.
- `--image ubuntu-plain` boots the plain image,
  reads no template listing and starts no bake.
  A named `--image` other than `ubuntu-plain`,
  and an explicit `run-commit` template,
  keep what they ask for and start no bake.
- A create and `mvm --backend beam update` remove expired mvm dev-tools templates they meet in the listing.
  No other listing removes one:
  `mvm --backend beam leftovers` names fresh and expired dev-tools templates and
  worktree run-commit templates with their ages,
  says "expired:
  the next create or `mvm update` removes it" for an expired one,
  and removes nothing.
  `mvm --backend beam remove-image <name>` removes one dev-tools template and refuses a run-commit template;
  `mvm --backend beam destroy` names the matching remove command for a template name,
  and `remove-template` refuses an mvm dev-tools template.
- What a create pays:
  one extra template listing call;
  when a bake starts,
  the small 2 vCPU,
  4 GiB spot machine for the minutes the recipe runs;
  and the stored template.
  Beam's storage page read 2026-12-23 says storage is not billed yet and planned
  pricing is 0.0001 USD per GB-hour of data stored,
  covering retained VM disk,
  volume and snapshot data,
  with empty disk capacity and shared base images excluded
  (`https://docs.beam.cloud/v2/vm/storage.md`,
  section "The root filesystem is durable").
  The template is private to the workspace and its root contains what the recipe installed.

## What Beam's pages say

Read on 2026-12-23 through the web fetch tool.

### Names, sizes and one image source

`https://docs.beam.cloud/v2/vm/configuration.md`
("CPU,
memory,
and root disk",
"Names and IDs",
"Metadata and creation retries"):
names are unique within a workspace and must begin with a lowercase letter and contain at most 24 lowercase letters,
digits or hyphens;
root disk default is 50 GiB,
maximum 100 GiB;
when creating from a template,
omitted configuration inherits the saved specification and explicit settings override it;
choose one image source:
registry image,
image ID,
Dockerfile or template.

`https://docs.beam.cloud/v2/vm/cli.md`
("Create",
"Snapshots and forks"):
`beam vm new` accepts `--template NAME_OR_ID`,
requires only one of `--image`,
`--image-id`,
`--dockerfile` and `--template`,
and templates and prebuilt images retain their desktop settings.
`beam vm template create VM_NAME [NAME]` takes `-d`/`--description TEXT`,
`--memory`,
`--public` and `--json`;
`beam vm template list` lists the workspace's templates;
`beam vm template rm NAME_OR_ID` removes one.
No template label option appears there,
so the description carries the full digest and the sealed name carries the time.

### What a template holds

`https://docs.beam.cloud/v2/vm/storage.md`
("Reusable templates",
"Clean up restore points"):
templates save a root and configuration for launching multiple environments;
templates are private to the workspace by default;
roots can contain credentials and application data,
and the page says to remove anything you do not want future environments to inherit before saving a template;
deleting an artifact does not remove VMs already created from it.
`beam vm template create devbox python-dev --description "Python tools
installed"` and `beam vm new another-dev --template python-dev` are the page's examples.

### Whether storage costs anything now

`https://docs.beam.cloud/v2/vm/storage.md`
("The root filesystem is durable"):
storage is not billed yet;
planned pricing is 0.0001 USD per GB-hour of data stored,
with no free allowance,
using the same usage credits as compute and covering retained VM disk,
volume and snapshot data,
including while compute is stopped;
empty disk capacity,
shared base images and internal copies are excluded.
Current compute rates are at `https://www.beam.cloud/pricing`.

### Whether a template expires on its own

The VM pages describe no automatic expiry for templates,
and the template list and create options carry no lifetime field.
The 24-hour rule is mvm's own:
mvm stops using an expired dev-tools template and removes it on a create or update,
and removes an expired `run-commit` template on the next `run-commit` at Beam.

## Whether `beam-container` can start from our own image

`https://docs.beam.cloud/v2/sandbox/configuration.md`
("Sandbox Configuration") and `https://docs.beam.cloud/v2/sandbox/overview.md`
say a sandbox is a container and accepts an `Image` object in the Python SDK,
with `image=Image(...)` or `Sandbox(image=...)`;
`https://docs.beam.cloud/v2/environment/custom-images.md`
says the `Image` class chooses a custom base image or builds one from a Dockerfile with `from_dockerfile()`.

The installed `beam` CLI (`beam-client` 0.2.245) offers `beam container create --image-id ID`
and describes that ID as "an existing image built with image build" (`beta9/cli/container.py`,
read 2026-12-23).
`beam image build` builds a container image from an `Image` object or `--dockerfile`
(`https://docs.beam.cloud/v2/reference/cli.md`,
section "Image").
No `beam container create` option takes a VM template,
`--template`,
`--dockerfile` or a registry `--image`.

So `beam-container` can start from a container image of our own,
through `--image-id` after `beam image build` (or through the SDK's `Image`),
but not from the stored dev-tools VM template this branch makes.
The dev-tools template is a VM root and template artifact,
and using it in a sandbox would need a separate container image built from a Dockerfile,
which is not a matter of passing an argument;
this branch did not build one and `beam-container` is unchanged.

## The live run

Measured on Beam on 2026-12-23 from 03:03:20-05:00 to 03:07:51-05:00,
one run of each step,
with the branch at `dcf63a8d53c`.

- A create with no stored template booted Beam's plain Ubuntu image in 3 seconds,
  said why,
  and started the bake beside itself.
- The bake took 175 seconds from its start to its end,
  144 of them for the recipe and 25 for saving the template.
  Destroying the first machine meanwhile did not disturb it.
- Two creates from the stored template took 3 and 6 seconds.
  One create of each kind says nothing about which boots faster;
  what the template saves is the time the tools take to install.
- Both machines had the recipe's digest in `/opt/mvm-dev-tools/manifest`,
  ran `node`,
  `cargo`,
  `git` and `podman`,
  and used 2.6 GB of a 49 GB disk.
- Their machine identities differed.
  No ed25519 SSH host key could be read in either machine,
  so none was shared;
  the check did not tell a missing key from an unreadable one.
- `mvm --backend beam leftovers` named the template and removed nothing,
  `remove-image` removed it,
  and no machine or dev-tools template of the run was left.

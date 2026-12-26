# What the Beam backend learns from Beam

Status:
unapproved and non-final.
A Pi run wrote this on 2026-12-16,
and its report cites no owner acceptance.
What is done:
mvm writes no ceiling for Beam's shared tier,
learns that refusal from Beam's own answer,
waits for room on Beam's account processor quota refusal and retries the same
request on the same tier until Beam accepts it or the caller's deadline passes,
without trying another tier,
and prints the day the published rates were read.
What is checked:
`rg` over the installed `beam-client`,
real `beam` invocations recorded here,
including the account processor limit try of 2026-12-17,
and the package's built tests and lints named in the run's report.
What is open:
whether Beam adds a command that prints tier ceilings,
VM tier prices or the
account's vCPU limit.

## What Beam's command prints about a tier's size

Checked on 2026-12-16 against `beam-client` 0.2.245
(`beam, version 0.2.245`):

- `beam vm new --help` lists `--cpu-tier [spot|shared|performance]` and states no ceiling for any tier;
- `beam machine --help`,
  `beam machine list --help` and `beam machine create --help`
  cover GPU inventory,
  reserved hardware and cluster-managed pool machines,
  and state no ceiling for a VM tier;
- `beam --json vm --help`,
  `beam --json machine --help` and `beam --json vm new --help`
  print the same help text,
  not JSON;
- `beam machine list --format json` printed an `inventory` of GPU offers
  (`gpu`,
  `serverless`,
  `on_demand`,
  `spot`) and a `machines` list,
  with no VM tier ceiling and no VM tier price.

So Beam's command states no ceiling for a tier.
Asking the shared tier for a machine larger than it can hold makes no machine and costs nothing,
and Beam's own refusal is the answer:

```text
# package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md -- stderr of the real command, exit status 1
Error: the shared tier supports at most 8 vCPU and 16 GiB RAM
```

The command run was:

```sh
# package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md
beam --no-input --json vm new --cpu 16 --memory 32768 --cpu-tier shared --no-desktop --no-ssh --ttl 600 <a throwaway name under the round's bl- prefix>
```

A follow-up `beam vm list --json` held no machine with that name and none with the round's prefix.
The installed `beam-client` 0.2.245 holds no copy of that string
(`rg` over its `beta9` and `beam` packages),
so the gateway answers it.

## What Beam's processor limit counts

Checked on 2026-12-17 against `beam-client` 0.2.245 and with one real try.

Beam's command and installed client state no per-tier concurrency limit.
The gateway client's `GetCpuTierCatalog` schema
(`beta9/clients/gateway/__init__.py` in the installed `beam-client`) describes
the workspace's tier policy,
hosted CPU pools and tier features,
and carries no
concurrency limit;
`concurrency_limit_reached` appears nowhere in the installed
package,
so the gateway answers it.
Beam's pricing page,
read on 2026-12-16
(`what-a-paused-beam-machine-keeps-and-costs.md`),
says:
"Concurrent vCPUs is the total CPU running at once across VMs,
sandboxes,
and serverless apps,
not a count of containers.
... Paused and stopped VMs don't count."

One real try filled the account to 30 running vCPUs on spot and asked for one on
shared:

- at 2026-12-17T01:04:09-05:00 the listing held two machines of other rounds,
  eight vCPUs each,
  on spot (16 vCPUs in all);
- under the try's `bz-` prefix,
  four spot machines of 4,
  4,
  4 and 2 vCPUs were
  made,
  bringing the account to 30 running spot vCPUs;
- at 30 running vCPUs a one-vCPU,
  1 GiB shared create exited 1 and answered:

```text
# package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md -- stderr of the real command
Error: concurrency_limit_reached: cpu quota exceeded
```

- the four `bz-` machines were removed at once,
  and the listing at
  2026-12-17T01:05:08-05:00 held none under `bz-`.

So the limit counts the account's running vCPUs across tiers,
not one tier's:
asking for shared cannot help once spot has used up the account's processors.
The real `mvm --backend beam create` waits on that account quota refusal and
retries the same request on the same tier until Beam accepts it or the caller's
`--quota-wait-seconds` deadline passes.
It prints one line when it starts waiting,
naming the account's 30 vCPUs and
the vCPUs the request needs,
and one line when Beam accepts the request;
a signal ends the wait as it ends a create.
A create that writes no deadline waits until Beam accepts the request or a
signal arrives.
When the deadline passes it reports the refusal in plain words,
with the number of running machines under the caller's prefix and
under mvm's own prefix,
and says the call works again when one of them ends;
it does not ask another tier.

## What Beam's command prints about hourly prices

Checked the same day:

- no `beam vm` command and no `beam machine` command prints an hourly price for a VM tier;
- `beam machine list --format json` prices only GPU offers
  (`hourly_cost_micros` under `on_demand` and `spot`);
- `beam-client` 0.2.245 computes a VM hourly price only inside `beam setup`,
  at `beta9/cli/setup.py:285`,
  from `GET <api_url>/payment/get-resource-rates/`;
  it sums one per-vCPU rate and one per-GiB rate with no tier word,
  and prints the figure only as a confirmation line during onboarding.

So the published per-tier rates stay in `package/mvm/cli/src/backend/beam/config.ts`
with the day they were read (`BEAM_RATES_READ_ON`,
2026-12-15),
and every line mvm prints gives that day.

## What mvm does with them

`package/mvm/cli/src/backend/beam/config.ts` holds no ceiling for shared.
A create asks for spot,
then shared,
then performance.
A capacity refusal on spot or shared moves to the next tier;
Beam's shared-size refusal moves from shared to performance;
an account processor quota refusal
(`concurrency_limit_reached`) waits for room and retries the same request on the
same tier until Beam accepts it or the caller's `--quota-wait-seconds` deadline
passes,
printing one line when the wait starts and one when Beam accepts it,
and at its deadline names the account's full processors,
the running machine counts under the caller's prefix and mvm's prefix,
and that the call works again when one of them ends,
asking for no other tier;
any other refusal,
such as a missing credential,
a network failure or a wrong image,
names Beam's masked words to the person and asks for no dearer tier.
The recogniser in `package/mvm/cli/src/backend/beam/failure.ts` tests the non-numeric words
`shared tier` and `supports at most`,
so a changed ceiling needs no code change.

## Stored dev-tools templates

Checked on 2026-12-23 from Beam's current documentation
(`https://docs.beam.cloud/v2/vm/configuration.md`,
`https://docs.beam.cloud/v2/vm/storage.md`,
`https://docs.beam.cloud/v2/vm/cli.md`):
VM and template names are at most 24 lowercase letters,
digits and hyphens,
templates carry a name and description with no label option,
`beam vm new` accepts only one of `--image`,
`--image-id`,
`--dockerfile` and `--template`,
and storage is not billed yet with planned pricing of 0.0001 USD per GB-hour.
The name packs the made-at time and eight digest characters;
the description carries the full digest.
What the template holds,
how a bake runs,
what a create pays,
and whether `beam-container` can start from our own image are in
[What a baked dev-tools template on Beam is](what-a-baked-dev-tools-template-on-beam-is.md).

## A machine with a graphics card has no KVM

Measured on 2026-12-25 at 02:26 with one machine
(`beam vm new --gpu RTX4090 --no-desktop --cpu 4 --memory 8192`),
which was removed right after:

- `nvidia-smi` named an NVIDIA GeForce RTX 4090 with 24,564 MiB and driver 580.126.18,
  and the driver's EGL and GLX libraries were there.
- `/dev/dri/renderD128` was there,
  `/dev/kvm` was not,
  and the processor showed neither `vmx` nor `svm`.
- The kernel was 6.18.64.

So a program can draw on the card there,
and a virtual machine inside,
such as the Android emulator with an x86_64 image,
has no hardware help.

## A command whose output is larger than Beam passes on

Checked on 2026-12-25 against `beam-client` 0.2.245 (`beta9` 0.1.303)
with one real invocation on a small Beam machine:

```sh
# package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md -- the probe
launcher exec -- mvm --backend beam exec <a Beam machine> -- 'yes A | head -c 100000000'
```

The guest command printed 100,000,000 bytes and exited,
and `mvm` exited 1 with nothing on standard output and this on standard error:

```text
# package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md -- stderr of the real command
mvm: the beam command for vm exec printed no JSON (exited 1): Error: rpc error: code = ResourceExhausted desc = grpc: received message larger than max (100000007 vs. 16777216)
```

The 16,777,216 bytes are the client's own gRPC message ceiling:

- `beta9/channel.py:47` of the installed client sets
  `GRPC_MAX_MESSAGE_SIZE = 16 * 1024 * 1024`.
- `beta9/channel.py:187-191` passes it as `grpc.max_receive_message_length`
  and `grpc.max_send_message_length` on the channel.
- `beta9/cli/vm.py:969-993` in `--json` mode reads each stream whole with
  `process.stdout.read()` and `process.stderr.read()` and prints one JSON answer.
- `beta9/abstractions/sandbox.py:1587-1611` fetches each stream as one unary
  `PodSandboxStdout` or `PodSandboxStderr` response,
  so a stream of that size
  arrives as one message larger than the ceiling.

The sentence mvm now prints instead names the guest command,
says its output was larger than Beam passes on,
says to write it to a file in the guest and bring that back with `mvm pull`
or `--pull` of `mvm run-commit`,
and quotes what arrived by its beginning and end with the count left out.
The streaming `beam vm exec` path `run-commit` uses reads each stream as a
series of chunks (`beta9/cli/container.py:112-118` and `:161-165`),
but a single response over 16,777,216 bytes still hits the same ceiling.
Checked on 2026-12-26 with one real streaming invocation on a small Beam
machine running a command that printed 20 MiB of small lines to standard
error and ended with status 7:

```text
# package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md -- stderr of the real streaming probe
✗ rpc error: code = ResourceExhausted desc = grpc: received message larger than 
max (20971527 vs. 16777216)
```

None of that 20 MiB response's lines arrived,
while 1 MiB printed a second earlier arrived whole before the error.
The client stopped a command still sleeping after its output;
a command that exited right after writing left its status file.
Ten MiB on standard output and ten MiB on standard error together succeeded,
so the ceiling applies to each stream's response separately.
The shared `run-commit` guest command script now leaves the command's status
in `/root/.mvm/command-status`,
and a streamed refusal is followed by one
short exec that reads it,
so a finished command's status and `--pull` files
survive;
without that file the refusal says what was lost and how to avoid it.
mvm keeps the JSON path for `mvm exec`
because it needs the guest exit code and both captured streams as one answer,
and a sentence about the limit is simpler than a second streaming capture path.
The record is
`doc/troubleshooting/beam-vm-exec-json-refuses-output-larger-than-16-mib.md`.

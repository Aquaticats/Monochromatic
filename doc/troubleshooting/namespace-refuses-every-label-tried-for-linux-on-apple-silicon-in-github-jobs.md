# Namespace refuses every label tried for Linux on Apple Silicon in GitHub Actions jobs

Observed on 2026-12-26 with `nsc` v0.0.614.
**Written by Claude**.
The owner asked for this page without a search for the cause and without workarounds,
so it holds neither.

## Symptom

Namespace enabled Linux on Apple Silicon for the workspace,
and a machine made with `nsc` is one.
A GitHub Actions job that asks for the same feature in `runs-on` never gets a machine:
GitHub shows the job as queued,
and the Jobs page of the Namespace dashboard marks it `IGNORED` with one of two messages.

- `the following label is invalid: <the label>`,
  for the feature's name in a `namespace-features:` label.
- `OS is not supported.`,
  for `apple` in the machine label.

A feature name Namespace does not know can also pass without a message.
The job then runs on an ordinary ARM machine.

Namespace's pricing page says that
[Linux arm64 workflows can run on Apple Silicon](https://namespace.so/pricing#:~:text=You%20can%20now%20run%20your%20Linux%20arm64%20workflows%20on%20Apple%20Silicon),
in early access.
It names no label.

## How to see it

A machine made with `nsc` is an Apple one:
`/proc/cpuinfo` on it shows `CPU implementer : 0x61`.

```sh
# run from anywhere, logged in to nsc; the machine ends by itself after ten minutes
nsc create --machine_type linux/arm64:4x8 --features EXP_LINUX_ON_APPLE_SILICON --duration 10m --bare
```

In a workflow,
these labels brought no machine:

- `nscloud-ubuntu-26.04-arm64-4x8-with-features` with `namespace-features:EXP_LINUX_ON_APPLE_SILICON`:
  the label is invalid
  ([run 51938089812](https://github.com/Aquaticats/Monochromatic/actions/runs/51938089812)).
- `nscloud-ubuntu-24.04-arm64-4x8-with-features` with `namespace-features:EXP_LINUX_ON_APPLE_SILICON=true`:
  the label is invalid.
- The same machine label with `namespace-features:features=EXP_LINUX_ON_APPLE_SILICON`:
  the label is invalid.
- `nscloud-ubuntu-24.04-arm64-apple-4x8`:
  the system is not supported.

These brought a machine,
and not an Apple one (`CPU implementer : 0xc0`):

- `nscloud-ubuntu-24.04-arm64-4x8`,
  as expected.
- `nscloud-ubuntu-24.04-arm64-4x8-with-features` with `namespace-features:exp.linux-on-apple-silicon=true`,
  a made-up name.

[Run 51938429000](https://github.com/Aquaticats/Monochromatic/actions/runs/51938429000) holds the jobs of every label
that names no run of its own here.

## What was not looked at

- The cause.
- The runner profile editor of the dashboard.
  `nsc github profile create` has no option for the feature,
  and `nsc github profile list --output json` shows no field for it.

## Message to Namespace's support

For the owner to send to `support@namespace.so`,
or as a reply to the message that enabled the feature.
Not sent yet.

```text
Subject: Which runs-on label gives a GitHub Actions job Linux on Apple Silicon?

Hi,

Thanks for enabling Linux on Apple Silicon for my workspace. With nsc it works: this gave me a machine within seconds, and /proc/cpuinfo on it shows CPU implementer 0x61.

  nsc create --machine_type linux/arm64:4x8 --features EXP_LINUX_ON_APPLE_SILICON

I would like to use it for GitHub Actions jobs as well. Your pricing page says "You can now run your Linux arm64 workflows on Apple Silicon!", but I can't find the label for it. This is what I tried in runs-on, and what the Jobs page of the dashboard says about each job:

1. nscloud-ubuntu-26.04-arm64-4x8-with-features
   namespace-features:EXP_LINUX_ON_APPLE_SILICON
   IGNORED, "the following label is invalid: namespace-features:EXP_LINUX_ON_APPLE_SILICON"

2. nscloud-ubuntu-24.04-arm64-4x8-with-features
   namespace-features:EXP_LINUX_ON_APPLE_SILICON=true
   IGNORED, "the following label is invalid: namespace-features:EXP_LINUX_ON_APPLE_SILICON=true"

3. nscloud-ubuntu-24.04-arm64-4x8-with-features
   namespace-features:features=EXP_LINUX_ON_APPLE_SILICON
   IGNORED, "the following label is invalid: namespace-features:features=EXP_LINUX_ON_APPLE_SILICON"

4. nscloud-ubuntu-24.04-arm64-apple-4x8
   IGNORED, "OS is not supported."

5. nscloud-ubuntu-24.04-arm64-4x8-with-features
   namespace-features:exp.linux-on-apple-silicon=true
   The job ran, but on a machine with CPU implementer 0xc0, the same as without the feature.

The jobs are in these two runs:
https://github.com/Aquaticats/Monochromatic/actions/runs/51938089812 (number 1)
https://github.com/Aquaticats/Monochromatic/actions/runs/51938429000 (numbers 2 to 5)

My questions:

- Can GitHub Actions jobs run on Linux on Apple Silicon today? If so, which label or runner profile setting selects it? I found no such setting in "nsc github profile create" either.
- If not yet, is it planned?
- In number 5 I made up the feature name, and the job ran without any warning. Could a job that asks for an unknown feature be refused, the way an invalid label is? Otherwise it can end up on the wrong kind of machine without anyone noticing.

Thanks!
```

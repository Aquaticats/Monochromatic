# Namespace gives a feature another name in GitHub job labels than in `nsc`, and ignores a name it does not know

Observed on 2026-12-26 with `nsc` v0.0.614.
**Written by Claude**.
The owner asked for this page without a search for the cause.

## Symptom

Linux on Apple Silicon is enabled for the workspace.
With `nsc` its name is `EXP_LINUX_ON_APPLE_SILICON`.
The same name in the labels of a GitHub Actions job brings no machine:
GitHub shows the job as queued,
and the Jobs page of the Namespace dashboard marks it `IGNORED`,
with `the following label is invalid: namespace-features:EXP_LINUX_ON_APPLE_SILICON`.

A lower-case name that Namespace does not know passes without a message.
The job then runs on a machine without the feature.

## The label that works

```yaml
# in a file under .github/workflows/
runs-on:
  - nscloud-ubuntu-26.04-arm64-8x16-with-features
  - namespace-features:linux-on-apple-silicon
```

The owner found the name:
a runner profile with "Linux on Apple Silicon" chosen under "OS & Architecture"
shows it in `nsc github profile list --output json`,
under `experimental_features`.
That is also the way to the name of another feature the dashboard offers.

Namespace's pages name the feature for `nsc` and in the
[table of machine shapes](https://namespace.so/docs/architecture/compute/machine-shapes#:~:text=Linux%20on%20Apple%20Silicon),
and their search finds no label for it.

## How to see it

`grep -m1 implementer /proc/cpuinfo` in the job tells the machines apart:
`0x61` is Apple,
`0xc0` is the ordinary ARM machine.

- `linux-on-apple-silicon` brought an Apple machine on Ubuntu 24.04 and on 26.04 with a cache volume
  ([run 51939725743](https://github.com/Aquaticats/Monochromatic/actions/runs/51939725743)),
  and so did the profile
  ([run 51939633093](https://github.com/Aquaticats/Monochromatic/actions/runs/51939633093)).
- `EXP_LINUX_ON_APPLE_SILICON`,
  the same with `=true`,
  and `features=EXP_LINUX_ON_APPLE_SILICON` were refused as invalid labels.
- `exp.linux-on-apple-silicon=true`,
  a made-up name,
  was ignored:
  the job ran on an ordinary ARM machine
  ([run 51938429000](https://github.com/Aquaticats/Monochromatic/actions/runs/51938429000)).
- `apple` in the machine label was refused with `OS is not supported.`

So a job that needs a feature checks for it in its first step.

## Message to Namespace's support

For the owner to send to `support@namespace.so`.
The question of the first draft,
which label it is,
is answered.
Not sent.

```text
Subject: Unknown names in namespace-features are ignored without a warning

Hi,

A GitHub Actions job of mine asked for a feature with a misspelled name:

  nscloud-ubuntu-24.04-arm64-4x8-with-features
  namespace-features:exp.linux-on-apple-silicon=true

It ran without any warning, on an ordinary ARM machine: https://github.com/Aquaticats/Monochromatic/actions/runs/51938429000 (job "experimental in lower case"). An upper-case name is refused as an invalid label, which I would have liked here too. Could a job that asks for an unknown feature be refused, or at least get a warning on the Jobs page?

A second, smaller thing: the label for Linux on Apple Silicon, namespace-features:linux-on-apple-silicon, is not on the Runner Labels page. I found it only in the JSON of a runner profile. nsc calls the same feature EXP_LINUX_ON_APPLE_SILICON, so I had tried that first.

Thanks!
```

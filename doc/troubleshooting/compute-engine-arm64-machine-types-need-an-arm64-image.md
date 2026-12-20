# Compute Engine ARM64 machine types need an ARM64 boot image

Recorded 2026-12-20T08:11:12-05:00 from the live Google Cloud `run-commit` run.
Unapproved and non-final;
the owner declares completion.

## Symptom

Creating a spot `n4a-highcpu-1` instance with the default
`ubuntu-2404-lts-amd64` image fails with exit status 1 before any instance
exists:

```console
# gcloud compute instances create mvm-wt-e00ccf035 ...
ERROR: (gcloud.compute.instances.create) Could not fetch resource:
 - Invalid resource usage: 'Requested boot disk architecture (X86_64) is not compatible with machine type architecture (ARM64).'
```

The create also removed the candidate boot disk `mvm-wt-...` it had made in
`us-east1-b` before removing the instance, and the listings showed neither.

## Root cause

`gcloud compute machine-types list --format=json` reports `architecture: ARM64`
for N4A types and omits the field for X86_64 types.
The default Ubuntu image family `ubuntu-2404-lts-amd64` is X86_64
(`ubuntu-2404-noble-amd64-v20261217`), while the ARM64 family is
`ubuntu-2404-lts-arm64`.
The price list holds ARM64 types cheaper than many X86_64 types, so a choice by
floors took `n4a-highcpu-1` and handed it an amd64 image.

## Fix

`gcloudImageArchitectureOf` reads `arm64` from the image name or family and
defaults to `X86_64`.
`floorAttempts` and the Google Cloud size listing keep only machine types whose
reported architecture matches it, so the default create takes the cheapest
X86_64 fitting type and an `arm64` image name takes ARM64 types.
A machine type named outright is still taken exactly as typed.

## Verification

- Live refusal quoted in section `Symptom` from the round 6 live `run-commit`.
- Stand-in unit control in `package/mvm/cli/src/backend/gcloud/gcloud-backend.unit.test.ts`
  holds ARM64 exclusion and inclusion for sizes, and
  `create-offers.unit.test.ts` holds it for create plans.

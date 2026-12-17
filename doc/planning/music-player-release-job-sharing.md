# Share setup between platform checks and release builds

## Current layout (2026-12-17T01:26:17-05:00)

The owner observed "Lots of jobs in the workflow can share one job instead."
Codex inspected `.github/workflows/music-player-release.yml` and the
[existing release plan](music-player-production-implementation.md).
The tests run on a release or a manual dispatch.
Keep that scope and the release gate.
The owner chose "A. Combine by target (Recommended)."
and then asked "13?
I had a feeling we can do better?
If really not,
justify."

The [successful rehearsal](https://github.com/Aquaticats/Monochromatic/actions/runs/49981931999) ran 18 jobs.
The Android replacement was skipped.
Each of the three Windows targets and both Alpine architectures had a test job and a packaging job.
The five test checkouts accounted for 208 runner seconds in that run.
This is an observation from `gh run view 49981931999 --json jobs`.
It does not predict the time saved.
The pairs overlapped,
used separate debug and release builds and could fail independently.

## Proposal

Run each target's tests and packaging on the same machine.
This would use 13 jobs on a successful full run.
Share checkout,
the matching Windows toolchain and the matching Alpine images.
Keep debug flags local to tests,
keep the distinct release build and check it before upload.
Keep the same platform selection and fail the release on a missing test or artifact.
Preserve the read-only test boundary when handling attestations.
A failed test can stop the target before release compilation.
A later failure can cost a repeat of that target's tests.
Serial work can delay publication.

Keeping separate jobs lets each half run and retry independently but duplicates setup.
Combining unrelated targets would also couple retries for different architectures.
Keep the Android replacement conditional on a repository failure so it gets another runner.
The checksum job has attestation rights and only the publication job needs repository write access.
Keep those permissions separate.
Use the current 0.1.16 workflow for the release already in progress.

## Further reductions (2026-12-17T01:32:07-05:00)

Codex checked the platform records and release permissions.
Combining detection and notices leaves 12 normal jobs.
The Android build waits for notice generation on full runs.
An Android-only rehearsal can still skip it.

Running glibc and Alpine sequentially per Linux CPU and both Windows x64 builds sequentially would leave 9 jobs.
These builds share the host and checkout but require separate toolchains.
In run 49981931999 all three pairs overlapped.
For instance both Windows x64 builds began at 05:19:33 UTC and the MSVC build ended at 05:32:36 UTC.
A GNU failure could require repeating that successful work.
Keep independent retries for the different toolchains unless the owner selects the smaller job count.
Keep the Android signing key out of desktop jobs and repository write permission out of checksum generation.
No combined workflow timing has been measured.

# Simultaneous Cargo rehearsals cancelled before any job starts

## Symptom at 2026-12-13T12:18:41+00:00

Codex dispatched dry runs of `.github/workflows/cargo-publish.yml` for the four shadow tools.
Each dispatch printed a GitHub Actions URL.
The runs for Cargo (`49108610253`),
pnpm (`49108610326`) and search (`49108610378`) ended as `cancelled` with empty job lists.
The mpm run (`49108610512`) built every target.
An open publication of the Git wrapper occupied the running slot.

## Cause

The workflow put rehearsals and uploads in the same `cargo-publish` concurrency group.
GitHub's default `queue: single` allows one pending run in a group.
An arriving run replaces the pending one.
The setting `cancel-in-progress: false` protects the running job only.
GitHub documents both properties in
`github/docs` at `data/reusables/actions/actions-group-concurrency.md`.

## Repair and verification at 2026-12-13T12:25:50+00:00

Commit `df2a14b8e9` puts dry runs in a group named for their crate.
A push or a manual publication still uses the shared upload group on every ref.
The workflow selects `queue: max` so additional runs can wait up to GitHub's queue limit.
A run arriving when that queue is full can still be cancelled.

Codex dispatched just the cancelled rehearsals at the repaired revision.
The GitHub runs for Cargo (`49109116839`),
pnpm (`49109116863`) and search (`49109116779`) all reported `in_progress` together.
Each acquired build jobs on both architectures for both C libraries.
The mpm artifacts from the original run remained available.

Inspect the run before dispatching another copy.
A cancelled run with a nonempty job list needs its own diagnosis.
The following read shows the conclusion,
the revision and any job that started.

```sh
# .github/workflows/cargo-publish.yml
gh run view "$run" --repo Aquaticats/Monochromatic --json headSha,status,conclusion,jobs
```

This record awaits owner review.
The simultaneous checks exercised rehearsals only.
They did not fill the queue or publish an archive.

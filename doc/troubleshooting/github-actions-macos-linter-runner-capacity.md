# GitHub Actions canceled the Intel Mac linter build while waiting for a macOS ARM64 runner

The Intel target and its runner were removed on 2026-12-17 ([No Intel Macs](../decision/no-intel-mac.md)).
The capacity failure itself can still hit the remaining `macos-latest` jobs.

## Symptom on 2026-12-14T16:31:54+00:00

The [first Intel job][first] and [its retry][second] for `monochromatic-lint` 0.5.2-alpha.32
at `30310bd32a` both ended with no runner name or checkout.
Each check had the same annotations.

```text
# GitHub check runs 151805750944 and 151818269400
The job was not acquired by Runner of type hosted even after multiple attempts
Due to capacity constraints, jobs targeting macOS arm64 runners may experience longer queue times.
```

The other seven binary jobs succeeded.
The release job needs the whole matrix and checks that the archive set is complete.
The version bump was on `main` but no release tag had been published.

[first]: https://github.com/Aquaticats/Monochromatic/actions/runs/49332461778/job/151805750944
[second]: https://github.com/Aquaticats/Monochromatic/actions/runs/49332461778/job/151818269400

## Root cause and scope

The matrix used the same host label for both Mac targets.
The [runner image list][labels] places `macos-latest` on ARM64 and `macos-26-intel` on x64.
The target triple tells Rust which binary to produce only after GitHub assigns a host.

```yaml
# .github/workflows/cargo-publish.yml at 30310bd32a, lines 2097 to 2105
- target: x86_64-apple-darwin
  runner: macos-latest
- target: aarch64-apple-darwin
  runner: macos-latest
```

GitHub reported capacity pressure.
These records establish that the Intel job did not acquire a runner.
They do not identify a fault in the compiler or prove that ARM64 was unavailable for every job.
The Apple Silicon build in the same run succeeded.
This differs from the [unsupported runner label](github-actions-macos-arm64-label.md) incident.

[labels]: https://github.com/actions/runner-images/blob/9f47b1a4f3726af317f5cffc93523969c1b4e0b8/README.md?plain=1#L31-L32

## Verified recovery

Codex changed the Intel target's runner in `484aa670eb`.
The other seven target definitions and the linter package tree stayed identical.

```yaml
# .github/workflows/cargo-publish.yml:2098-2101
- target: x86_64-apple-darwin
  runner: macos-26-intel
- target: aarch64-apple-darwin
  runner: macos-latest
```

The [native Intel job][native] and [Apple Silicon job][apple] acquired runners,
passed checkout and produced the two signed archives.
Codex downloaded both [published Mac archives][released],
verified the SHA-256 digests and GitHub attestations against `484aa670eb`,
and checked that the Mach-O headers identified x86-64 and ARM64 respectively.
Neither executable was run on a Mac in this check.
The Intel target now depends on the availability and support lifetime of that explicit image.
The package still requires every archive.
Changing a workflow requires a new run and rebuilds the other targets too.

[released]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-lint-v0.5.2-alpha.32
[native]: https://github.com/Aquaticats/Monochromatic/actions/runs/49339621039/job/151831528042
[apple]: https://github.com/Aquaticats/Monochromatic/actions/runs/49339621039/job/151831527924

## Verification

Codex read the failed annotations,
compared the job definitions and checked the linter trees for equality.
Run these read-only commands from the repository root.

```bash
# Compare the recorded jobs and the package contents.
gh api repos/Aquaticats/Monochromatic/check-runs/151805750944/annotations
gh api repos/Aquaticats/Monochromatic/check-runs/151818269400/annotations
gh api repos/Aquaticats/Monochromatic/actions/jobs/151831528042
gh api repos/Aquaticats/Monochromatic/actions/jobs/151831527924
git diff --exit-code 30310bd32a 484aa670eb -- package/linter/monochromatic-lint
```

## What did not work

Retrying only the canceled job preserved the seven completed builds but requested the same runner label.
The second attempt again ended without a runner.
GitHub's service status showed Actions as operational during the first wait.
That status alone did not establish availability in this runner pool.

## Upstream filing decision

Codex searched the `actions/runner-images` issues for the exact runner failure,
capacity constraints and macOS queue times.
No matching image bug surfaced.
The repository's out-of-scope catalog listed no applicable exclusion.

- The reported failure occurred before an image was assigned.
- Hosted runner allocation belongs to GitHub and there is no demonstrated image code change to make.
- Both runner labels are documented and both acquired a job in the corrected run.
- The search found no image-maintainer request for a change addressing these logs.
- The observations do not establish a reproducible defect in the runner images.
- The tested patch changes local host selection and provides no upstream patch to propose.

There is no upstream filing or message.
This report cites no owner acceptance,
rejection or requested edits for the runner change.

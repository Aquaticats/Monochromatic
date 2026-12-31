# Release the Browser Selector from CI as GitHub pre-releases

## Status

Unapproved and non-final,
written by Claude on 2026-12-31,
citing the owner's message of that day and no review by another vendor.

The owner wrote on 2026-12-31:

> Release the new browser selector too.

`.github/workflows/browser-selector-release.yml` builds the release from that day on.

## What is released, where, and for whom

**Written by Claude**,
after [the system monitor's releases](system-monitor-releases.md),
whose reasons hold here too:

- A GitHub pre-release with the tag `browser-selector-v<version>`,
  because the project is under active development.
- One archive for Linux x86_64 and one for Linux ARM64 (aarch64),
  built on `ubuntu-24.04` and `ubuntu-24.04-arm` in one run.
- Each archive holds the three programs (`monochromatic-browser-selector`,
  `monochromatic-browser-selector-server`,
  `monochromatic-browser-selector-file-pages-holder`),
  the launcher entry,
  `README.md`,
  the license texts,
  `THIRD-PARTY-LICENSES.txt` and `INSTALL.txt`.
- The release carries the two archives,
  one license notices file and `SHA256SUMS`,
  each attested with GitHub build provenance.
- It is for Linux users of the Browser Selector:
  the picker a desktop starts for links and local web pages.
- The first version is `0.1.0`,
  which was on `main` before the workflow,
  so a push that raises the version starts the next release.

The release runs its own tests through `.github/actions/release-rust-tests`,
on x86_64 and ARM64 Linux,
and attests and publishes nothing before both legs passed,
as the owner asked on 2026-12-26
([a product release runs its own tests](a-product-release-runs-its-own-tests.md)).

## Why no approval step

The system monitor's release stops at an approval because its files need a graphics card and a ZFS pool to be checked,
which the GitHub runners do not have.
The Browser Selector has neither:
its tests run in the nested compositor with the software driver,
its archive is checked on the runner,
and no file of it needs a real computer to be verified.
So this workflow has no job `checked` and no environment,
and the checksums job attests and the release job publishes what that run tested and built.

## Why nothing on crates.io

Nothing of the Browser Selector is published to crates.io.
The crates are `publish = false`,
and a version published to crates.io can never be taken back,
even when a release is wrong.
The release is the GitHub pre-release alone,
and its source is the tree at its tag.

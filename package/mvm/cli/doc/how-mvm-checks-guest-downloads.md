# How mvm checks guest downloads

## Before the bake

[The downloader](../src/image.ts) hashes a cached file before returning it for use.
It hashes a new download as the response is written to a temporary file.
Only bytes matching the expected digest can replace the old file,
except for the [first observation of a ReactOS nightly](#reactos-nightlies).
A failed download or mismatch leaves the old cache entry intact.
A digest of a download says nothing about changes made to a template or a running guest.

### Fixed images and installers

- [The registry](../src/registry.ts) records Alpine's published SHA-512 and Fedora's SHA-256.
  Keep the versioned filename, URL and digest together when updating an entry.
- Windows Server and VirtIO use SHA-256 pins for specific ISOs.
  The [source investigation][sources] found no publisher checksum for either exact ISO.
  Review the new source and bytes before changing a pin.
  Changing VirtIO also requires checking the [extracted serial drivers][drivers].
- The ReactOS guest agent keeps its existing SHA-256 pin.
  The archive on the VirtIO ISO depends on Windows APIs absent from ReactOS.

### Ubuntu and WinFsp

[The publisher readers](../src/published-image-digests.ts) require a single matching entry.
Ubuntu's `SHA256SUMS` must name the exact requested file.
GitHub's WinFsp release must provide one installer with its own HTTPS address and SHA-256.
A cached file without a usable record can be checked against the current metadata.
An old image might legitimately differ from today's published bytes.
In that case a new download must pass the current check before use.

[Local records](../src/verify-image-download.ts) in `images/.verification/` are scoped by source and URL.
A publisher record also names the exact verified content.
An interruption after recording the new digest and before publishing the file
therefore leaves the old file verifiable offline.
On a new request the file has to hash to the expected value again.
The records are ordinary files in the caller's cache.
Anyone who can change both a file and its records can defeat this local comparison.

### ReactOS nightlies

Keep following the selected nightly.
The build server does not supply checksums for these archives.
The first download logs a warning and records the digest under the build URL.
An atomic link creates that record only if absent.
A simultaneous bake must match the same bytes.
Changing the temporary bake folder leaves this comparison in place.
A changed archive or damaged record stops the bake.
The check detects later changes without authenticating the first copy.

## Evidence at 2026-12-21T15:42:10-05:00

Pi checked the publishers and Codex implemented and tested the [decisions][answers] for [issue 194][issue].
The owner chose “Verify old downloads before use”,
“Compare both cached ISOs to fresh HTTPS downloads and pin matching copies in the repository”
and “Keep following nightlies.”
No separate acceptance of the implementation is recorded.

Codex fetched the Windows Server evaluation ISO and VirtIO ISO from the exact HTTPS addresses in the registry.
The Windows download had 6,014,152,704 bytes and the VirtIO download had 877,373,440 bytes.
Each matched the existing copy byte for byte with `cmp` and by SHA-256.
Neither comparison authenticates a first copy independently.
The Alpine and Fedora values matched the publisher checksums.
This check did not verify detached signatures or publisher keys.

A built consumer in a disposable home exercised the fresh ISOs and copies of the cached files.
It requested only GitHub's WinFsp metadata, Ubuntu's manifest and Ubuntu's replacement image.
Ubuntu changed from 621,284,352 bytes to 607,831,552 bytes.
A second pass refused all network requests and returned checked bytes for Alpine, Fedora, Windows, Ubuntu,
VirtIO, WinFsp and the ReactOS guest agent.
The [moving download tests](../src/verified-image-cache.unit.test.ts) used simulated nightly responses.
They checked changed bytes, a damaged record and conflicting concurrent first downloads.

The [fixed template fixture](../src/fixed-image-templates.unit.test.ts) originally used the production Ubuntu URL
with a synthetic file.
Verification caused three complete downloads and Codex stopped a fourth.
The fixture now rejects any network request and supplies the checksum of its own bytes.
Its cases passed with that guard.

[answers]: ../../../../doc/decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md
[drivers]: ../src/reactos-guest-files.ts
[issue]: https://github.com/Aquaticats/Monochromatic/issues/194
[sources]: ../../../../doc/planning/mvm-verifying-images-and-guest-installers.md

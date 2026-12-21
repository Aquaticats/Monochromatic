# Verifying downloaded mvm images and guest installers

## What the downloads can prove at 2026-12-21T14:58:58-05:00

For [issue 194][issue] Pi checked the [registry][specs],
[cache writes][writes] and the publishers' metadata.
Codex checked the actual cached files against those results.
The [owner's answers](../decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md) accept the recommended choices.

The registry is TypeScript code shipped with `mvm`.
The [cache writer][writes] downloads to a separate file before a rename
and generally accepts an existing download by its presence.
That is where a mismatched new file should be refused before it can replace an old file.
The installed image is separate from a template baked from that image.
Checking the download cannot authenticate changes made later inside a guest.
The checkout no longer downloads Mise for Windows.

### Digests the publishers supplied

- Ubuntu Noble's `current/SHA256SUMS` names the same image as the registry.
  The Ubuntu file cached on November 30 has 621,284,352 bytes.
  The current download reports 607,831,552 bytes and a different SHA-256.
  A difference from today's checksum does not prove damage to an older image.
- Fedora Cloud Base 43 provides a signed checksum file.
  The cached image matched the SHA-256 in the line naming that image.
- Alpine published a SHA-512 file and a detached signature.
  Its SHA-512 matched the cached cloud image.
- GitHub's WinFsp release lists the digest for the exact installer.
  The cached MSI matched that SHA-256.
- The [ReactOS guest agent][react] matched its existing repository digest.
  The current check runs after publication.
  The serial driver files already have individual checks.

Pi checked the presence of signature files.
No signature or public key was verified.
A checksum read from the same HTTPS host detects damaged or mismatched downloads
but cannot independently establish the publisher's identity.

### Where a checksum was missing

The current Windows evaluation link leads to an ISO with 6,014,152,704 bytes.
The evaluation page also links to a different build.
Neither the checked page nor the download headers gave us a digest of the registry's ISO.
The VirtIO stable link points through HTTP redirects.
The release directory's checksum file names RPM files and omits the ISO.
Codex calculated local digests for the cached ISOs.
These identify the local copies only.

The [ReactOS decision][nightly] says "We're only supporting nightly+ for reactOS."
The selected build follows the newest eligible commit on `master`.
The source publishes no checksum beside that nightly.
Requiring a repository digest on every newly selected build would stop automatic selection.

### Choices and recommendation

Codex recommends verifying the matching publisher digests before publication
and storing the verified digest with its source for offline cache reuse.
Retain the existing pins for the ReactOS guest agent and drivers.
A mismatched replacement must leave the previous file intact.
For an old download without a recorded digest,
check the available publisher metadata or pinned value before relying on the file.
If that cannot establish a match,
fetch and verify a replacement when online.
This avoids describing a previously unchecked file as verified.
Allowing old files indefinitely keeps more offline installs working at the cost of that evidence.

For the Windows and VirtIO ISOs,
Codex recommends comparing an independent HTTPS download with the existing cache
and recording a matching fingerprint and exact artifact in the repository.
A publisher change would require review.
This prevents silent changes after the initial comparison,
but does not certify the original publisher.
Leaving the ISOs unpinned would preserve moving links without detecting replacements.
There is no reason to use an HTTP redirect for the pinned VirtIO artifact.

For ReactOS,
Codex recommends retaining nightly selection,
identifying any download without a publisher digest as such
and recording its locally computed digest for subsequent reads.
That detects later corruption and leaves the first download unverified.
Restricting creates to manually fingerprinted nightlies would give a stable comparison
at the cost of the newest-build behavior.

[issue]: https://github.com/Aquaticats/Monochromatic/issues/194
[specs]: ../../package/mvm/cli/src/registry.ts
[writes]: ../../package/mvm/cli/src/image.ts
[react]: ../../package/mvm/cli/src/reactos-guest-files.ts
[nightly]: mvm-creates-reactos-guests-from-nightly-builds.md

## Implementation checked at 2026-12-21T15:56:43-05:00

Codex implemented the [owner's answers](../decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md).
The package [records the checks and their limits][results].
The verification shipped at `db0f89486d6`.
A clean installation of `0.0.171` and a fresh Windows bake from the checked media passed.
The linked GitHub alerts 241 and 223 had already been marked fixed at 2026-07-15T23:09:07+00:00
against the historical `packages/cli/mvm/src/image.ts` path.
Their state did not verify the current downloader.

[results]: ../../package/mvm/cli/doc/how-mvm-checks-guest-downloads.md

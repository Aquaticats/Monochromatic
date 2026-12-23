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
  Keep the versioned filename,
  URL and digest together when updating an entry.
- Windows Server and VirtIO use SHA-256 pins for specific ISOs.
  The [source investigation][sources] found no publisher checksum for either exact ISO.
  Review the new source and bytes before changing a pin.
  Changing VirtIO also requires checking the [extracted serial drivers][drivers].
- The ReactOS guest agent keeps its existing SHA-256 pin.
  The archive on the VirtIO ISO depends on Windows APIs absent from ReactOS.

### Ubuntu, CachyOS Server Edition and WinFsp

[The publisher readers](../src/published-image-digests.ts) require a single matching entry.
Ubuntu's `SHA256SUMS` must name the exact requested file.
CachyOS Server Edition publishes `SHA256SUMS` beside every release asset under the same
`latest/download` address,
and mvm requires one matching line for the exact level's `.qcow2` before accepting the bytes,
recording it under the `cachyos-sha256sums` source.
The release list is signed by CachyOS's release key `F3B607488DB35A47` in a detached
`SHA256SUMS.sig`,
which mvm does not verify.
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
It requested only GitHub's WinFsp metadata,
Ubuntu's manifest and Ubuntu's replacement image.
Ubuntu changed from 621,284,352 bytes to 607,831,552 bytes.
A second pass refused all network requests and returned checked bytes for Alpine,
Fedora,
Windows,
Ubuntu,
VirtIO,
WinFsp and the ReactOS guest agent.
The [moving download tests](../src/verified-image-cache.unit.test.ts) used simulated nightly responses.
They checked changed bytes,
a damaged record and conflicting concurrent first downloads.

The [fixed template fixture](../src/fixed-image-templates.unit.test.ts) originally used the production Ubuntu URL
with a synthetic file.
Verification caused three complete downloads and Codex stopped a fourth.
The fixture now rejects any network request and supplies the checksum of its own bytes.
Its cases passed with that guard.

[answers]: ../../../../doc/decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md
[drivers]: ../src/reactos-guest-files.ts
[issue]: https://github.com/Aquaticats/Monochromatic/issues/194
[sources]: ../../../../doc/planning/mvm-verifying-images-and-guest-installers.md

## Windows bake and transfers at 2026-12-21T15:56:43-05:00

Codex checked [issue 194][issue],
[the boot failure][boot] and [drive-letter transfers][paths].
The [private registry publication][release] succeeded.
The checkout ran the merged implementation at `db0f89486d6`.
Codex installed `@monochromatic-dev/mvm-cli@0.0.171` in a separate consumer
and tested its `mvm` command with no package source directory.
The owner requested the single installed command and [subcommand][answers].
This record cites no separate acceptance of the fixes.

### Boot from the verified installation media

The disposable `HOME` and `XDG_CACHE_HOME` held the checked images and no Windows template.
The normal user libvirt session had no matching domain.
Codex ran `mvm --backend libvirt create --image windows v194bdec21` from the checkout.
The output confirmed matching digests for Windows Server,
VirtIO and WinFsp.
The installer reached the agent on SATA.
The binding boot reached it again on SATA with an extra VirtIO disk.
After the switch the verification boot waited from 15:50:04 to 15:51:04 Toronto time for the agent.
It answered.
The command captured a dated template and started the requested guest from it.
The installed command read `viostor` with `Start=0` and reported the VirtIO file sharing service running.

### Use the installed command in the consumer

The guest used `virtiofs` by default.
Codex pushed different files to `C:\setup-tools.ps1` and `Z:\setup-tools.ps1`.
The guest's SHA-256 values matched their respective sources and differed from each other.
The drive transfer left no drive-letter filename in the host share.
Pulling from `C:\setup-tools.ps1` and `z:/setup-tools.ps1` reproduced each source with `cmp`.
A guest command wrote eight binary fixture bytes,
including zero and non-ASCII values,
to `C:\validate\logs\all-logs.zip`.
The guest agent returned those exact bytes.
This checks binary transport at the reported path.
It does not require a valid zip archive.

The installed command destroyed the guest.
The prefix listing was empty.
Codex found neither test domain in the libvirt list or QEMU process list.
The guest and template setup folders were gone.
The shared daemon remained under its own idle policy.

### Other checks of the same release

- `mvm scan-a-branch` returned 0 for clean input,
  1 for a finding and 2 for invalid input.
  The standalone command was absent.
- An isolated Beam stand-in gave the installed command the provider's observed 24-character refusal.
  It explained the `mvm-` prefix and 20 available characters.
  A simulated 28-character refusal yielded 24.
  Each case made one creation attempt on the spot tier.
  Neither case rented a machine.
- The installed OVHcloud backend rejected `create --from dev_01 dev-2` before provider use.
  The lifecycle test also checked the stand-in received no call.

[boot]: https://github.com/Aquaticats/Monochromatic/issues/1109
[paths]: https://github.com/Aquaticats/Monochromatic/issues/7137
[release]: https://github.com/Aquaticats/Monochromatic/actions/runs/50894987059

## Live ReactOS download at 2026-12-21T15:59:46-05:00

Codex used the installed package's `newestReactosBuilds` and `downloadIfMissing`.
The selected `x64-msvc-win-dbg` archive had 87,816,696 bytes.
The first request logged “Unverified first download of ReactOS nightly”.
A separate read of the archive matched the stored SHA-256.
With network requests blocked,
a copy in a new bake folder passed.
After appending bytes to that copy the download check refused it offline.
The recorded digest stayed intact.
This tests the archive through the published library.
It did not boot a ReactOS guest.
Codex closed [issue 194][issue],
[issue 1109][boot] and [issue 7137][paths] after the live checks.

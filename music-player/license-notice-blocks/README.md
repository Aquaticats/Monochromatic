# license-notice-blocks

Splits the third-party license notices of the music player into the blocks the Licenses page lists.

The desktop music player and the Android app show the same notice text their builds pack.
Both used to keep separate splitters,
so the page could only draw what one app's splitter knew.
This crate owns the one rule:
section titles,
subsection titles,
wrapped prose and preformatted lines,
in file order,
with every block bounded in line count.
It knows neither Slint nor Android.

Status:
unapproved and non-final.
The crate holds the splitter moved out of the apps so both can share it;
checks and measurements live in the round's report.

## Public surface

- `license_notice_blocks`:
  `LicenseBlockKind`,
  `LicenseBlock`,
  `LICENSE_BLOCK_MAX_LINES` and `split_license_notices` cut the notice text into blocks.
- `uniffi_ffi` (feature `uniffi`):
  `split_license_notices` exposes the same splitter to Kotlin through UniFFI's JNI backend.

## Speed test

`tests/time_grows_linearly.rs` times `split_license_notices` over growing notice-like text with
`assert_time_grows_linearly`,
so a splitter that repeated work per line fails the ordinary suite.

## Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/music-player/license-notice-blocks:<task>`.

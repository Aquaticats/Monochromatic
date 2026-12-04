# Music player README and gallery

Open work of the music player's README,
gallery and 0.1.14 release.
What is decided about the README and the gallery is in `package/music-player/design/decisions.md` (D141 and D142),
the capture tooling and its rules in `package/music-player/readme-gallery/README.md`,
and every capture in `package/music-player/readme-gallery/doc/captures.md`.

## State

Music player 0.1.14 is published (`music-player-v0.1.14`,
run 47237815617,
2026-12-03T20:15-05:00):
a pre-release with all twelve files and `SHA256SUMS`,
after the dependency update,
D135 to D139,
E3,
playback resumption,
and the new gallery and README.
Its release facts,
and the failures its dry runs met,
are in `doc/runbook/release-the-music-player.md`.

The README on `main` holds 34 desktop views and 30 Android views,
32 images per colour scheme,
against the owner's "about 45" and "every user-visible state" (D141).

The coverage round `music-player-readme-gallery-complete-coverage-2026-12-04` ran from 2026-12-03T20:27-05:00
and reached its time bound at 23:37-05:00,
two minutes after its last Android capture ended.
Its branch `feat/music-player-readme-gallery-complete-coverage` holds 54 desktop and 46 Android captures,
the inventory of every user-visible state in `package/music-player/readme-gallery/doc/states.md`,
and the README text for the new states;
`b22ac4fdb1` committed what the round had left uncommitted.
The owner's AVIF bar of 85 (answer of 2026-12-03T21:00:36-05:00,
recorded in the package README's "The AVIF settings") is built on that branch in `d49d62b80a`,
and unit `music-player-readme-gallery-avif-at-bar-85-2026-12-04`,
started at 2026-12-03T23:42:25-05:00,
re-encodes every capture at it,
logging to `~/temp/agent/music-player-readme-gallery-complete-coverage-2026-12-04-scratch/keep/avif-at-bar-85.log`.

The work log through 0.1.14 and the owner answers of 2026-12-02 that this page used to carry are moved:
owner decisions to D135 to D142,
measurements and tool behaviour to the package docs and `doc/troubleshooting/`.

## Next actions

1.  Gallery coverage,
    once the AVIF unit ends:
    read its log for an image that failed,
    look at the new AVIFs,
    replace the package README's measurement paragraph (taken at the first bar of 90) with the settings kept at 85,
    commit the AVIFs and the regenerated capture list,
    and merge the branch to `main`.
    Then run `markdown/autofix` with the linter built from main,
    the URL check,
    and a logged-out look at github.com
    (pairs side by side,
    three image pixels per CSS pixel,
    the dark hero).
2.  The Android notice covers the deck's mode control on the cover display
    (`android-details-fold-cover-*` and `android-trash-fold-cover-*` on the coverage branch),
    where D8 puts it "floating over the list near the bottom edge",
    and D29,
    as D83 amends it,
    keeps "16dp owner separation".
    Round `music-player-android-notice-floats-over-the-list-above-the-deck-2026-12-04`
    (branch `fix/music-player-android-notice-floats-over-the-list-above-the-deck`,
    from `d49d62b80a`),
    moves it,
    tests it and recaptures the two notices;
    it also reports whether the desktop's narrow window has the same overlap
    and what sets the notice's colour in the light scheme,
    since D8 says "a small dark pill" and the light captures show a light one.
    After it merges,
    its notice images are re-encoded,
    and the fix ships only with the next release.
3.  `avif --only <image>` rewrites `target/gallery/avif-measurements.json` with that image alone,
    and the capture list it writes then has no AVIF line for any other image
    (`runAvif` in `package/music-player/readme-gallery/src/avif-run.ts`):
    item 2's re-encode needs the route to keep what an earlier run measured.
4.  The `cargo:ssimulacra2_rs` toolchain row (`2d2e8cbf2d` on `feat/toolchain-cargo-rows-install-without-default-features`)
    waits for an `mpm-shadow` release that decodes `cargoNoDefaultFeatures`;
    unit `wait-for-mpm-shadow-release-carrying-cargo-no-default-features-2026-12-03` records the tag
    in `~/temp/agent/mpm-shadow-release-carrying-cargo-no-default-features-wait-2026-12-03/keep/release-tag.txt`.
5.  `markdown/autofix` for HTML images needs a `monochromatic-lint` release newer than 0.5.2-alpha.31;
    until then the session runs the linter built from main for that step.
6.  The owner skipped the two Pixel 6 checks for now (answer of 2026-12-03T21:00:36-05:00,
    "Skip for now"):
    a media Play key with nothing saved stays untested in the published 0.1.14,
    and `EM1`'s `--one-device` server is not yet shown to leave the phone alone.
7.  Smaller items found on the way:
    `capture:android` does not build the APK it installs;
    Robolectric's API 37 colour captures differ from API 36 (the unit tests render at 36,
    `doc/troubleshooting/robolectric-api-37-pixel-captures-differ-from-api-36.md`).

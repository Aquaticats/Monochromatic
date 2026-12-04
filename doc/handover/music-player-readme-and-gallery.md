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
and every capture is re-encoded at it,
with the settings kept and their sizes in that README section and in `doc/captures.md`.
A Pi review of the branch at `fa54f437f1` ended at 2026-12-04T00:51-05:00;
`5158507233` fixes what it found and names what it dismissed,
and D141 now records the coverage option the owner picked.

The work log through 0.1.14 and the owner answers of 2026-12-02 that this page used to carry are moved:
owner decisions to D135 to D142,
measurements and tool behaviour to the package docs and `doc/troubleshooting/`.

## Next actions

1.  Gallery coverage:
    merge the branch to `main`,
    then run `markdown/autofix` with the linter built from main,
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
    its notice images are re-encoded with `avif -- --only <image>`,
    and the fix ships only with the next release.
3.  The `cargo:ssimulacra2_rs` toolchain row (`2d2e8cbf2d` on `feat/toolchain-cargo-rows-install-without-default-features`)
    waits for an `mpm-shadow` release that decodes `cargoNoDefaultFeatures`;
    unit `wait-for-mpm-shadow-release-carrying-cargo-no-default-features-2026-12-03` records the tag
    in `~/temp/agent/mpm-shadow-release-carrying-cargo-no-default-features-wait-2026-12-03/keep/release-tag.txt`.
4.  `markdown/autofix` for HTML images,
    and for refreshing the oid of an object URL whose file changed,
    needs a `monochromatic-lint` release newer than 0.5.2-alpha.31:
    on 2026-12-04 the installed 0.5.2-alpha.31 reported neither on the music player README,
    while a build from main found 47 stale oids and 16 relative HTML images there.
    Until then the session runs that build over standard input,
    `monochromatic-lint --config=<file> --stdin --stdin-filename=<path> --fix-content < <path>`,
    with a configuration of one block that selects `**/*.md` and `**/*.mdx`
    and sets `markdown/lfs-image-url` to `{ "severity": "warn", "exclude": ["package/ssg/"] }`;
    `--fix` alone applies only whitespace fixes,
    and a path argument instead of standard input writes nothing back.
5.  The owner skipped the two Pixel 6 checks for now (answer of 2026-12-03T21:00:36-05:00,
    "Skip for now"):
    a media Play key with nothing saved stays untested in the published 0.1.14,
    and `EM1`'s `--one-device` server is not yet shown to leave the phone alone.
6.  Smaller items found on the way:
    `capture:android` does not build the APK it installs;
    Robolectric's API 37 colour captures differ from API 36 (the unit tests render at 36,
    `doc/troubleshooting/robolectric-api-37-pixel-captures-differ-from-api-36.md`).

# Music player README and gallery

Open work of the music player's README,
gallery and 0.1.14 release.
What is decided about the README and the gallery is in `package/music-player/design/decisions.md` (D141,
D142),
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

The README merged with its image URLs written by the linter built from `main`
(75 of 75 Worker URLs verified,
67 images loading on github.com logged out),
and the October gallery's 20 PNGs are deleted.
The committed gallery holds 34 desktop views and 30 Android views,
32 images per colour scheme,
against the owner's "about 45" and "every user-visible state" (D141).
The AVIF bar is still the owner's 90 in `SSIMULACRA2_THRESHOLD` (`readme-gallery/src/avif-settings.ts`);
the answer that changes it to 85 is item 5.

One thing on the desktop blocks the coverage round,
and only the owner can do it:
the emulator's crash-consent dialog has to be answered once,
or every launch of that AVD copy stops before it opens its console port
(`doc/troubleshooting/android-emulator-crash-consent-dialog-blocks-a-launch.md`).

The work log through 0.1.14 and the owner answers of 2026-12-02 that this page used to carry are moved:
owner decisions to D135 to D142,
measurements and tool behaviour to the package docs and `doc/troubleshooting/`.

## Next actions

1.  Gallery coverage:
    the gallery has 32 images per colour scheme against the owner's "about 45" and "every user-visible state";
    round `music-player-readme-gallery-complete-coverage-2026-12-04` inventories every state,
    captures the missing ones (feedback messages,
    the trash flow,
    the Android notification and lock-screen cards among them),
    fixes the capture list's stale "What is not here" text,
    and adds the images to the README.
    After it merges,
    the session runs `markdown/autofix` with the linter built from main,
    the URL check,
    and a logged-out look at github.com (pairs side by side,
    three image pixels per CSS pixel).
2.  The folder dialog in the nested session:
    `browse/ctrl-shift-o` fails on every end-to-end run;
    round `nested-wayland-session-file-chooser-dialog-maps-2026-12-04` diagnoses why a GTK window does not map there
    and fixes it.
    The failure and the probe that showed the dialog never maps are in
    `doc/troubleshooting/nested-wayland-session-file-chooser-dialog-draws-no-window.md`.
3.  The `cargo:ssimulacra2_rs` toolchain row (`2d2e8cbf2d` on `feat/toolchain-cargo-rows-install-without-default-features`)
    waits for an `mpm-shadow` release that decodes `cargoNoDefaultFeatures`;
    unit `wait-for-mpm-shadow-release-carrying-cargo-no-default-features-2026-12-03` records the tag
    in `~/temp/agent/mpm-shadow-release-carrying-cargo-no-default-features-wait-2026-12-03/keep/release-tag.txt`.
4.  `markdown/autofix` for HTML images needs a `monochromatic-lint` release newer than 0.5.2-alpha.31;
    until then the session runs the linter built from main for that step.
5.  Owner answers of 2026-12-03T21:00:36-05:00,
    to the questions asked through the question tool:
    the AVIF bar becomes 85 ("Change the bar to 85.",
    a free-text answer in place of keeping 90 or scoring at display size);
    E3's 7.5 mm hinge floor stays;
    the four smaller veto-open choices stay
    (all recorded in `package/music-player/design/decisions.md` under E3,
    D135 and D139);
    the two Pixel 6 checks are skipped for now,
    so a media Play key with nothing saved stays untested in the published 0.1.14,
    and `EM1`'s `--one-device` server is not yet shown to leave the phone alone.
    The bar change is built after the coverage round (item 1) ends,
    in its worktree,
    where its captures are:
    `SSIMULACRA2_THRESHOLD` in `package/music-player/readme-gallery/src/avif-settings.ts` becomes 85,
    with the package README,
    the task description,
    the capture list's generated text and the unit test that names the value,
    and `mise run //package/music-player/readme-gallery:avif` re-encodes every image.
6.  Smaller items found on the way:
    `capture:android` does not build the APK it installs;
    Robolectric's API 37 colour captures differ from API 36 (the unit tests render at 36,
    `doc/troubleshooting/robolectric-api-37-pixel-captures-differ-from-api-36.md`);
    `doc/runbook/release-the-music-player.md` still names `Aquaticat/` URLs and the old mise route for the Android job.

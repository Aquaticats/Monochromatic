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

The README on `main` shows every state `package/music-player/readme-gallery/doc/states.md` lists,
54 desktop and 46 Android captures,
each encoded at the owner's AVIF bar of 85
(answer of 2026-12-03T21:00:36-05:00,
recorded with the settings kept in the package README's "The AVIF settings");
the coverage branch merged as `fa0b0a2190` at 2026-12-04T01:24:37-05:00.
A logged-out look at github.com right after showed all 101 README images loaded,
each with at least three image pixels per CSS pixel,
27 light and dark pairs side by side,
and both hero images on their dark source in the dark scheme;
`check:markdown-urls` verified the 109 Worker URLs of the repository's Markdown.
The worktree `.claude/worktrees/music-player-readme-gallery-complete-coverage-2026-12-04` is kept on purpose:
its ignored `target/gallery` holds the capture and AVIF records that next action 1's `avif -- --only` carries over.

The work log through 0.1.14 and the owner answers of 2026-12-02 that this page used to carry are moved:
owner decisions to D135 to D142,
measurements and tool behaviour to the package docs and `doc/troubleshooting/`.

## Next actions

1.  The desktop notice sits a fixed 96 px above the window's bottom edge
    (`FeedbackOverlay` in `desktop-app/ui/app_window.slint`),
    which on the narrow window puts it on the deck's mode control (the deck is 287 px tall there),
    against D29's "16dp owner separation".
    Round `music-player-desktop-notice-floats-above-the-deck-2026-12-04`,
    on branch `fix/music-player-desktop-app-notice-floats-16px-above-the-deck`,
    confirms it in the running app,
    places the notice 16 px above the deck on the narrow window and 16 px above the list on the unfolded one,
    and tests both.
    After it merges,
    the coverage worktree merges main,
    recaptures the desktop sessions that show the `copy`,
    `details` and `trash` views,
    re-encodes their images and refreshes their README links as next action 4 says;
    main's writer of `doc/captures.md` now wraps the list with `monochromatic-lint --stdin --fix`
    (`src/captures-document.ts`,
    merged as `f93a862da9`),
    so the recaptured list comes out passing `markdown/semantic-line-breaks` the way the committed one does.
    The Android fix (`f23d09ed22`),
    the gallery images from its build (`b2534c88c4`),
    and the placement cases and README corrections its review asked for (`8b9869f56d`) are on main.
    Both fixes reach users only with the next music player release.
2.  The notice's colour is the owner's question,
    asked on 2026-12-04:
    D8 says "a small dark pill",
    and no record names a colour role.
    `FeedbackOverlay.kt` picks `surfaceContainerHigh` for Undo and notices,
    which `PlayerTheme.kt` maps to `surfaceHigh`:
    `#E8E7EE` in the light scheme and `#1E1F25` in the dark one,
    so the pill is pale in the light scheme;
    the desktop overlay uses the same token.
    Material 3's own snackbar takes `InverseSurface` as its container
    (`SnackbarTokens.kt` in androidx),
    which is dark in the light scheme and light in the dark one.
    The question tool's call went unanswered and timed out at 2026-12-04T04:13:09-05:00,
    which reads as no answer,
    so the question is asked again.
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
    `doc/troubleshooting/robolectric-api-37-pixel-captures-differ-from-api-36.md`);
    `desktop-e2e`'s `lint:oxlint` fails on two warnings in files this work left alone
    (`src/session-launch.unit.test.ts:325`,
    `no-template-curly-in-string`,
    and `src/session.ts:400`,
    `no-await-in-loop`).

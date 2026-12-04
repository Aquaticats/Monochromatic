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

1.  The notice floats 16 px above whatever owns the bottom edge in both apps on main:
    the desktop fix merged as `edba39a2fc`
    (on the narrow window the card had ended 191 px inside the 287 px deck),
    the Android fix as `f23d09ed22` with its review's cases and README corrections as `8b9869f56d`.
    The gallery's Android images come from the fixed build (`b2534c88c4`);
    its desktop notice images still show the old placement until next action 2's recapture.
    Both fixes reach users only with the next music player release.
2.  The owner answered the notice colour question at 2026-12-04T05:04:11-05:00 with "Inverse colours (Recommended)",
    recorded in D8:
    the Undo and notice pill takes the inverse surface colour,
    its text the inverse on-surface colour and its action the inverse primary colour.
    Round `music-player-notice-pill-inverse-colours-2026-12-04`
    (unit `pi-music-player-notice-pill-inverse-colours-2026-12-04`,
    branch `feat/music-player-apps-notice-pill-takes-the-inverse-surface-colours`)
    built it in both apps;
    its draft report measured the pill in the running desktop app at 12.765 to 1 against the list in light mode
    and 16.765 to 1 in dark mode,
    where the raised surface gave 1.228 and 1.278.
    It leaves one red test in each app:
    the theme sweep finds the `Undo` label under the pressed layer below AA 4.5 for some accents,
    worst 4.387 to 1 (dark scheme,
    accent `#008758`),
    because the round tinted the action's hover and pressed layer with the inverse on-surface colour,
    as the round's brief asked.
    Material 3's snackbar tints that layer with the label's own colour:
    Compose's `Snackbar.kt` provides `LocalContentColor provides actionContentColor` around the action,
    and `SnackbarTokens` give the action label `InversePrimary` in every state.
    At the default accent that raises the pressed pair from 4.535 to 5.017 to 1 in dark mode
    and from 5.098 to 5.679 to 1 in light mode,
    so the next step is to run the sweep with a label-coloured layer
    and,
    if every accent holds,
    make that change on the branch in both apps.
    The round also drew the pill's focus ring in the pill's neutral text pair,
    because D117's `primary` ring reaches only 1.725 to 1 and 1.362 to 1 on the pill;
    the owner answered at 2026-12-04T06:11:56-05:00 with "Accent ring,
    inverse primary (Recommended)",
    recorded in D117:
    on the pill the near ring takes the inverse primary and the outer ring the inverse surface,
    a change the branch still needs in both apps.
    No gallery image shows a focused pill,
    so the ring does not change the recapture.
    Round `music-player-notice-pill-action-layer-and-focus-ring-take-the-inverse-primary-2026-12-04`
    (unit `pi-music-player-notice-pill-action-layer-and-focus-ring-take-the-inverse-primary-2026-12-04`,
    started 2026-12-04T06:15:57-05:00 on the same branch and worktree)
    makes both changes,
    shows the changed guards failing first,
    runs the sweeps,
    and samples the focused ring in the running desktop app.
    After the branch merges,
    the coverage worktree merges main,
    recaptures the sessions that show the `copy`,
    `details` and `trash` views on both platforms
    (the Android ones from a debug APK built from main,
    because `capture:android` installs the APK it finds and builds none),
    re-encodes their images with `avif -- --only`,
    refreshes their README links as next action 4 says,
    and is then removed;
    main's writer of `doc/captures.md` wraps the list with `monochromatic-lint --stdin --fix`
    (`src/captures-document.ts`,
    merged as `f93a862da9`),
    so the regenerated list passes `markdown/semantic-line-breaks` as the committed one does.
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

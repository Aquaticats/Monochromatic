# Music player README and gallery

Open work of the music player's README,
gallery and releases.
What is decided about the README and the gallery is in `package/music-player/design/decisions.md` (D141 and D142),
the capture tooling and its rules in `package/music-player/readme-gallery/README.md`,
and every capture in `package/music-player/readme-gallery/doc/captures.md`.

## Current player work (2026-12-17T02:31:38-05:00)

The owner requested "update handover now and update it as you go."
Codex verified that [0.1.16](https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.1.16) is published
and the desktop launcher is running the downloaded Linux executable.
The release checks and the new single-run procedure are in the [runbook](../runbook/release-the-music-player.md).
See the package design decisions D106 and D136 for the wheel and alignment checks.

### Check the Android heading and the next player build (2026-12-17T03:29:02-05:00)

The owner asked "The dir/title in the deck looks uncentered and too huge on my phone?"
Codex [measured a separate problem at 150% text](../troubleshooting/music-player-android-deck-heading-at-large-text.md).
The heading layout remains unchanged.
Keep Android on system sizing and compare the visible text at the Pixel's scale when changing the layout.

The owner specified "I want it to display on the right side when it allows."
Codex verified the Settings changes in the desktop app and Android emulator.
See D132 in [the player decisions](../../package/music-player/design/decisions.md).
The Tab S4 was available for the stock Settings reference, then disconnected from USB before app testing.
No test build was installed on either physical device.
The owner authorized publication of the completed changes with "Publish."
Keep [light mode](https://github.com/Aquaticats/Monochromatic/issues/7018) on hold for the owner's decision.

### Verify Music Player 0.1.17 (2026-12-17T03:38:26-05:00)

Codex merged the version bump in `872a70681ff` after the owner said "Publish."
[Production run 50012094810](https://github.com/Aquaticats/Monochromatic/actions/runs/50012094810)
started on that push. Follow this run and retry only failed jobs.
The focused checks are recorded in D132. Both Cargo workspaces resolved offline with their locks enforced,
and Claude Sonnet reported no blocker in the version diff.
Codex verified an [exact Gradle cache hit](../decision/ci-caching.md#gradle-downloads-for-the-player)
and successful Android signing on the first runner.
Check the remaining [grouped jobs](../decision/music-player-releases.md),
then the production tag, downloads, checksums, attestations and APK certificates.
The Pixel large-text heading is outside this release.

### Remove the remaining local worktrees

Codex removed the temporary remote branches and verified that the release and workflow changes are on `origin/main`.
The diagnostic workflow is preserved by runs 49981048907 and 49981820746 and a verified local Git bundle.
The Git policy service refused to remove `.claude/worktrees/music-player-release-0-1-16`
and `.claude/worktrees/music-player-gradle-plugin-resolution`.
Its scan reported mounts held by Podman pause processes and the Git policy service itself.
Leave those shared processes alone.
Retry ordinary worktree removal after the mounts are released.

## State

The README on `main` shows every state `package/music-player/readme-gallery/doc/states.md` lists,
54 desktop and 46 Android captures,
each encoded at the owner's AVIF bar of 85
(answer of 2026-12-03T21:00:36-05:00,
recorded with the settings kept in the package README's "The AVIF settings");
the coverage branch merged as `fa0b0a2190` at 2026-12-04T01:24:37-05:00.
A logged-out look at github.com right after showed all 101 README images loaded,
each with at least three image pixels per CSS pixel,
27 light and dark pairs side by side,
and both hero images on their dark source in the dark scheme.
Its notice images now show the inverse pill with the desktop text centred:
the merge `3bc5d58ed4` (2026-12-04T11:28:21-05:00) took every desktop image from one capture of `3c6f542ed3ee`
and the four Android notice images from a debug build of `999e630fda`,
all searched again at the bar of 85,
and `check:markdown-urls` then verified the 109 Worker URLs of the repository's Markdown;
the logged-out look was not repeated after that merge,
which changed only object ids in the README.
The capture and AVIF records that `avif -- --only` carries over sit in the main checkout's ignored
`package/music-player/readme-gallery/target/gallery`,
copied there from the coverage worktree before it was removed.

The work log through 0.1.14 and the owner answers of 2026-12-02 that this page used to carry are moved:
owner decisions to D135 to D142,
measurements and tool behaviour to the package docs and `doc/troubleshooting/`.

## Next actions

1.  The pill's pause while in use ships in 0.1.15
    (D8 as amended;
    each app's README,
    "How long the pill stays").
    Open:
    neither the pause nor the Android accessibility timeout has been tried on a physical device;
    on API 26 to 28 the pill keeps its own 4 s,
    where Compose's wrapper that Material 3 calls keeps a message with a control until it is dismissed
    while touch exploration is on,
    and following it there too is a proposal,
    not built;
    on Android a message shown again with the same id and the same text is equal,
    so it is not reported again,
    and a different id replacing a held pill gets a new surface that the round read as held only once the pointer moves.
2.  `markdown/autofix` for HTML images,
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
3.  The owner skipped the two Pixel 6 checks for now (answer of 2026-12-03T21:00:36-05:00,
    "Skip for now"):
    a media Play key with nothing saved stays untested in the published 0.1.14 and 0.1.15,
    and `EM1`'s `--one-device` server is not yet shown to leave the phone alone.
4.  Smaller items found on the way:
    `capture:android` does not build the APK it installs;
    Robolectric's API 37 colour captures differ from API 36 (the unit tests render at 36,
    `doc/troubleshooting/robolectric-api-37-pixel-captures-differ-from-api-36.md`);
    `desktop-e2e`'s `lint:oxlint` fails on two warnings in files this work left alone
    (`src/session-launch.unit.test.ts:325`,
    `no-template-curly-in-string`,
    and `src/session.ts:400`,
    `no-await-in-loop`);
    `//package/monorepo-task/core-exec:test:unit` failed on the timer branch (based on main `2d938a4a94`)
    in files this work left alone:
    `root-task-shared-shapes.unit.test.ts` flags the root `lint:monochromatic-lint` body
    (its `runWorkspaceNode` call for `lint-monochromatic-lint` reads `forwardedArgumentWords()`),
    and `daily-update-peer-hold` with three other `daily-update-*` suites fail too.

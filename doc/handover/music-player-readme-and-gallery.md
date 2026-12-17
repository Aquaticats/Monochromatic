# Music player README and gallery

Open work of the music player's README,
gallery and releases.
What is decided about the README and the gallery is in `package/music-player/design/decisions.md` (D141 and D142),
the capture tooling and its rules in `package/music-player/readme-gallery/README.md`,
and every capture in `package/music-player/readme-gallery/doc/captures.md`.

## Current player work (2026-12-17T11:56:48-05:00)

The owner said "Do it, release." for [issue 7020](https://github.com/Aquaticats/Monochromatic/issues/7020).
Codex reproduced the [heading defect](../troubleshooting/music-player-android-deck-heading-at-large-text.md)
with the public 0.1.17 APK and synthetic media on a private Android emulator.
The physical phone and tablet are disconnected.
The owner added "The CJK characters sit higher or lower than “Shuffle”."
Codex checked [the CJK label](../troubleshooting/music-player-android-shuffle-cjk-alignment.md)
in both states at 130%, 150% and 200% against the installed APK.
The heading and CJK changes passed 1560 Android tests and lint.
The review found a 5 px height shift at 200%. Codex fixed it in `4af363a7f8b`.
The deck passed 19 targeted tests, Detekt and the emulator recheck after the change.
The [test profile fix](../troubleshooting/music-player-test-session-overwrite.md)
passed 39 focused tests and the original disposable session checksum still matches.
Claude Sonnet reported no publication blocker in the follow-up review.
Codex confirmed the 200% screenshot showed complete glyphs.
The 0.1.18 merge `817b31dade8` reached `origin/main`.
The [production run](https://github.com/Aquaticats/Monochromatic/actions/runs/50095900952)
is building all targets. Codex confirmed the detector selected a production run.
The Android job signed both builds on the first runner.
Follow the desktop checks, then verify the public files, provenance and installed APK.
Keep issue 7020 open until a user has used the distributed fix.
[Light mode](https://github.com/Aquaticats/Monochromatic/issues/7018) awaits the owner's decision.

### Publish the desktop follow-up

The owner chose "Publish 0.1.19 after checks (Recommended). Run the production workflow once for all platforms."
The owner specified "HE-AAC uses an installed FFmpeg on desktop, without bundling it."
Publish after 0.1.18 is public and these checks pass.
The worktree branch is `fix/music-player-decode-he-aac-and-remember-notices`.
Use the [release runbook](../runbook/release-the-music-player.md).

Codex reproduced the [suppressed display update](../troubleshooting/music-player-paused-restore-position.md)
and checked `5f91db72036` on the running desktop app with disposable profiles.
The 38 progress tests passed. Leave the live installed session undisturbed.

The owner chose "Notify once per unchanged file".
Codex verified the [five-launch test](../troubleshooting/music-player-repeated-unplayable-notification.md)
and [playback, seeking and peak measurement](../troubleshooting/symphonia-he-aac-sbr.md)
on an isolated desktop with a byte-identical copy of the original input.
The app reads the MP4's audio track through installed FFmpeg and measures in a single streaming pass.
The release candidate includes `b913ad31ef7`, which keeps a cached peak from clearing a current failure.
Desktop Clippy passed. Check the remaining nextest results, review and public release.
Do not overwrite the installed profile or original media.

### Remove the remaining local worktrees

Codex removed the temporary remote branches and verified that the release and workflow changes are on `origin/main`.
The diagnostic workflow is preserved by runs 49981048907 and 49981820746 and a verified local Git bundle.
The Git policy service refused to remove `.claude/worktrees/music-player-release-0-1-16`
and `.claude/worktrees/music-player-gradle-plugin-resolution`.
Codex retried both ordinary removals at 2026-12-17T04:34:17-05:00.
The mount checks still reported Podman pause processes and the Git policy service itself.
The 0.1.17 release worktree and its local and remote branches have been removed.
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

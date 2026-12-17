# Music player README and gallery

Open work of the music player's README,
gallery and releases.
What is decided about the README and the gallery is in `package/music-player/design/decisions.md` (D141 and D142),
the capture tooling and its rules in `package/music-player/readme-gallery/README.md`,
and every capture in `package/music-player/readme-gallery/doc/captures.md`.

## Current player work (2026-12-17T12:38:31-05:00)

### Confirm Android use after publication

Codex published and [verified 0.1.18](../runbook/release-the-music-player.md#published-music-player-0118-2026-12-17t121341-0500).
Keep [issue 7020](https://github.com/Aquaticats/Monochromatic/issues/7020)
open until a user has used the distributed fix.
The emulator upgrade and public APK checks passed. Both physical devices are disconnected.
[Light mode](https://github.com/Aquaticats/Monochromatic/issues/7018) awaits the owner's decision.

### Publish the desktop follow-up

The owner chose "Publish 0.1.19 after checks (Recommended). Run the production workflow once for all platforms."
The owner specified "HE-AAC uses an installed FFmpeg on desktop, without bundling it."
The 0.1.19 merge `bd41947cadc` reached `origin/main` after 0.1.18 was public.
Codex is watching the [production run](https://github.com/Aquaticats/Monochromatic/actions/runs/50113294287).
Codex confirmed [Gradle cache reuse](../decision/ci-caching.md#confirmed-production-reuse-on-0119-2026-12-17t123831-0500).
Follow the desktop checks and verify public files per the [release runbook](../runbook/release-the-music-player.md).
The isolated emulator is paused at 150% text with the public 0.1.18 APK installed.

Codex reproduced the [suppressed display update](../troubleshooting/music-player-paused-restore-position.md)
and checked `5f91db72036` on the running desktop app with disposable profiles.
The 38 progress tests passed. Leave the live installed session undisturbed.

The owner chose "Notify once per unchanged file".
Codex verified the [five-launch test](../troubleshooting/music-player-repeated-unplayable-notification.md)
and [playback, seeking and peak measurement](../troubleshooting/symphonia-he-aac-sbr.md)
on an isolated desktop with a byte-identical copy of the original input.
The app reads the MP4's audio track through installed FFmpeg and measures in a single streaming pass.
The release candidate includes `b913ad31ef7`, which keeps a cached peak from clearing a current failure.
Codex reproduced a skip losing a recovery while measurement was running and a saved position landing on another track.
Both paths passed on the running desktop after `e37a5c05ef5`.
The release checks cover all 1759 enabled desktop tests across runs, including 175 affected tests on that revision.
Clippy passed. Claude Sonnet found no publication blocker after the skip correction.
The owner has not yet chosen whether to update the Linux installation.
Keep the installed profile and original media intact.

### Remove the remaining local worktrees

Codex removed the merged 0.1.18 and 0.1.19 remote branches and confirmed both heads belong to `origin/main`.
The 0.1.18 worktree was removed automatically and its local branch has gone.
The Gradle experiment is preserved by runs 49981048907 and 49981820746 and a verified local Git bundle.

At 2026-12-17T12:33:10-05:00 the Git policy wrapper returned `cancelled` at the unmount step
on ordinary `git worktree remove` for these managed clones in `.claude/worktrees`.

- `music-player-gradle-plugin-resolution`
- `music-player-release-0-1-16`
- `music-player-he-aac-and-notifications`

The automatic cleanup reported inaccessible session-locker processes.
The direct command did not prove an unmount.
Privileged `fuser --mount --verbose` showed only the mount in this namespace.
Retry the normal Git command when the service can verify the mounts.
Leave the screen locker, shared Podman processes and mount namespaces alone.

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

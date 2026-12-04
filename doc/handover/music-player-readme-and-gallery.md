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

Music player 0.1.15 is being released,
not yet published:
the owner,
asked whether to publish 0.1.15 with everything merged since 0.1.14,
answered "Publish now.
And this is standing authorization for this session."
(received 2026-12-04T17:17:02-05:00).
The version commit `61e65337a2` sits on branch `chore/music-player-release-0-1-15`
(worktree `.claude/worktrees/music-player-release-0-1-15-2026-12-04`,
with no upstream,
so nothing it pushes reaches `main`);
its dry run is run 47437313512,
started 2026-12-04T17:21:01-05:00,
watched by the user unit `music-player-0-1-15-dry-run-watch`,
which writes its result under `~/temp/agent/music-player-release-status-check-2026-12-04/keep/`;
a Claude Sonnet release gate reads the changes since `music-player-v0.1.14` beside it.
Both dry runs passed all 18 jobs:
47437313512 on `61e65337a2`,
and 47441300008 on `8eab8a5afd`,
the branch after `main`'s daily updates of 2026-12-04 were merged in
(they moved both lock files and the Rust nightly the jobs install).
The gate found nothing that fails the workflow or ships a regression;
its findings are folded into `doc/runbook/release-the-music-player.md` (`74a1e328d9`).
The merge `284b1354a0` (2026-12-04T18:26:16-05:00,
its tree the one checked against the dry run) started release run 47446746918.
Its first attempt failed in `test-alpine-x86_64`,
so nothing was published and no tag was made:
the smoke's PipeWire scenario waited for "audio output buffer sizes",
and the engine's only meter report held one short callback,
which logs the underrun warning instead and never the sizes line.
The failed job is rerun as attempt 2,
watched by the user unit `music-player-0-1-15-release-run-attempt-2-watch`.
The smoke fix,
which accepts either line,
is on branch `fix/music-player-desktop-app-alpine-smoke-reads-an-underrun-report-as-the-buffer-sizes`
(worktree `.claude/worktrees/music-player-alpine-smoke-underrun-report-2026-12-04`),
shown by a busybox `grep` control in Alpine 3.24.2;
its CI dry run waits until the release run has ended,
because a dispatch would join the release's concurrency group.
Until 0.1.15 is published 0.1.14 stays the latest release,
and the README's images show the inverse,
centred pill that 0.1.14 does not have.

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

1.  The notice placement,
    the inverse-colour pill with its accent focus ring and the centred desktop pill text are on main
    (placement `edba39a2fc` on the desktop,
    `f23d09ed22` and `8b9869f56d` on Android;
    colours and ring `3f157cb95c`,
    D8 and D117 as amended on 2026-12-04;
    centred text `59047b2eb8`)
    and reach users only with the next music player release.
    The focused ring on the pill was sampled in the running release build afterwards
    (`#BAC5EE` on the light mode pill,
    7.48 to 1,
    and `#455481` on the dark mode pill,
    5.91 to 1;
    `package/music-player/desktop-app/README.md`,
    "What colour the pill takes").
2.  The owner's answer of 2026-12-04T12:13:14-05:00 ("Pause while in use (Recommended)") is built in both apps
    and on main (merge `9206c33e1a`;
    D8 as amended,
    its sentence on the time before corrected in `70de360305`;
    each app's README,
    "How long the pill stays"):
    the Undo and notice pill's visible time stops while keyboard focus is inside it or the pointer is over it,
    starts over once both have left,
    and on Android follows a longer system accessibility timeout on API 29 and later.
    It reaches users only with the next music player release.
    The pause is shown by window and Robolectric tests that failed first with the hold planted out,
    and the accessibility timeout on the Pixel 9 Pro Fold emulator image
    (4.7 s with no timeout set against 29.0 s at 30 s;
    the Android README,
    "How long the pill stays");
    neither has been tried on a physical device.
    On API 26 to 28 the pill keeps its own 4 s,
    where Compose's wrapper that Material 3 calls keeps a message with a control until it is dismissed
    while touch exploration is on;
    following it there too is a proposal,
    not built.
    A DeepSeek review of the merge found that every desktop projection rebuilt the feedback cards,
    so a pill held through one was never released,
    and that Android lost the stop when File details was shown again under its one id;
    both reproduced red and are fixed on main (merge `d10875ac05`:
    the desktop keeps one row model and rewrites rows in place),
    and the Android platform call has its own tests (merge `89466edceb`).
    Stated limits,
    not built:
    on Android a message shown again with the same id and the same text is equal,
    so it is not reported again,
    and a different id replacing a held pill gets a new surface that the round read as held only once the pointer moves.
3.  `markdown/autofix` for HTML images,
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
4.  The owner skipped the two Pixel 6 checks for now (answer of 2026-12-03T21:00:36-05:00,
    "Skip for now"):
    a media Play key with nothing saved stays untested in the published 0.1.14,
    and `EM1`'s `--one-device` server is not yet shown to leave the phone alone.
5.  Smaller items found on the way:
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

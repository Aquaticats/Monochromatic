# Music player README and gallery

Open work of the music player's README,
gallery and releases.
What is decided about the README and the gallery is in `package/music-player/design/decisions.md` (D141 and D142),
the capture tooling and its rules in `package/music-player/readme-gallery/README.md`,
and every capture in `package/music-player/readme-gallery/doc/captures.md`.

## Current player work (2026-12-17T01:58:21-05:00)

The owner asked "update handover now and update it as you go."
Codex owns the work and checks here.
The owner chose "Include it in 0.1.16 after its checks pass" for the wheel fix and "1,
and /troubleshooting-doc slint."
for duration-sized desktop clocks using Inter's tabular digits.

### Reproduce and fix the selection jump

The owner reported "Select a song,
scroll down,
select another song,
there is a chance the scrollbar just scrolls back up and selects the original song or the song just after the original song."
The owner clarified "Right pane desktop wide screen,
playing."
and "wheel."
Codex reproduced the setup with silent audio in a 1280 by 644 window at scale 3.
The initial selection of row 14 from row 1 after 12 wheel notches worked at offset 720.
Codex reproduced the jump with playback started from the deck and keyboard focus outside the list.
The wheel took the right pane to offset 720.
Clicking row 12 selected it while a focus reveal returned the view to offset 0.
The same click then selected row 2.
The control with focus already in the list kept its offset.
The new window test failed with a scroll offset of 0 instead of 720.
Codex changed pointer focus and the hidden keyboard target.
The fixed player selected song 12 at offset 720 and the repeated click paused it at that offset.
The keyboard controls and the regression passed in the 173 selected window tests.
The review also found that returning to the player window after scrolling could reveal the old keyboard target.
The window test reproduced the jump before the activation guard and passed after it.
The desktop candidate passed 197 selected tests and lint.
The full Linux suite then passed 1745 tests and skipped the opt-in refresh cost measurement.
Repeat the interaction on the published binary.

### Check the clock width and visual review process

The owner asked whether flexbox would prevent the misalignment,
how to prevent the review mistake and how to improve the fixed clock slots.
"Inter has tabular number mode."
Codex measured Inter's proportional digits and tabular advances in the bundled font.
The font maps U+E071 through U+E07A to the tabular digits with 1328 units per advance.
Keep normal accessible clock text.
Slint 1.19.1 rejected both property names.
The desktop test caught the fixed-width defect at `10:00` and passed on the updated clocks.
The title insets were 97 and 97 physical pixels.
Clocks measured 97 and 96 and the selector measured 93 on each side.
See [Slint tabular clocks](../troubleshooting/slint-tabular-clock-digits.md).
The owner approved the tighter screenshot rule,
which landed in `80d62de22fb` and passed the generated-file and rendered checks.

### Publish Music Player 0.1.16

The owner chose "Publish 0.1.16 after the checks pass".
Run 49981931999 passed before the wheel and clock changes.
The deck,
animation and icon changes passed local checks.
Codex cancelled superseded runs 49986226529,
49987235659 and 49987990987.
After the daily update changed the Rust nightly,
Codex merged `main` including the Android engine worker split into `chore/music-player-release-0-1-16`.
Run 49988918125 at `6f3f1429888` was superseded when the daily update committed the player Cargo locks.
Codex cancelled that run.
Run 49989451286 at `00516501a5f` includes both focus paths,
the Inter clocks and the toolchain and Cargo updates.
The rehearsal passed all 18 required jobs.
Codex verified the 12 files and checksums and merged the checked candidate into `main` as `7d1fafd2d8b`.
The next checks are production run 49994781807,
the public downloads,
provenance and the installed Linux launcher.
Issue 6942 was closed again citing truncation on `main`.
Codex reopened it and marked it `blockedBy:production-use`.
Keep it open until a user has used the published correction.

### Verify Android recovery and cache writes

Codex reproduced HTTP 429 for the Kotlin Compose plugin in run 49981048907.
A new Gradle process,
a dependency refresh and an empty Gradle home all failed there.
Another runner got HTTP 200.
The fresh-runner handoff passed in fixture run 49981820746.
The signed Android job passed without invoking the fallback in run 49981931999.
See [Gradle resolution](../troubleshooting/gradle-compose-plugin-rate-limit.md).
Verify the first Gradle download cache saved by `main`.

### Share setup in future releases

The owner chose "Combine detection and notices" and "Share by OS and CPU."
The follow-up branch `ci/music-player-share-platform-setup` keeps that change separate from 0.1.16.
Codex grouped selected targets into five desktop jobs and kept Android recovery conditional.
The plan passed checks of all 511 nonempty platform subsets.
The checksum verification passed the original files and rejected an altered file with the same name.
The owner requested "Update the runbook."
The runbook now calls for a single production run.
Finish the workflow checks and merge without starting a release.
The owner also requested "Avoid wasting compute,
even if free for us for now."
and "Don't just limit it to compute."
The broader rules in `0fc00ece152` passed validation and generated-file checks.

## State

Music player 0.1.15 is published (`music-player-v0.1.15`,
the second attempt of run 47446746918,
2026-12-04T18:58:01-05:00,
from the merge `284b1354a0`):
a pre-release with all twelve files and `SHA256SUMS`,
with the notice pill floating above the deck,
its inverse colours and focus ring,
the centred desktop pill text,
the pill's pause while in use with the Android accessibility timeout,
the review fixes,
and the daily updates of 2026-12-04.
The owner,
asked whether to publish 0.1.15 with everything merged since 0.1.14,
answered "Publish now.
And this is standing authorization for this session."
(received 2026-12-04T17:17:02-05:00).
Its dry runs,
the check of a download as a user would make it,
and the failure its first attempt met are in `doc/runbook/release-the-music-player.md`.
Its Claude Sonnet release gate,
a same-vendor second pass,
found nothing that fails the workflow or ships a regression;
its findings are folded into that runbook (`74a1e328d9`)
and into `doc/decision/music-player-releases.md` (the APK size).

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

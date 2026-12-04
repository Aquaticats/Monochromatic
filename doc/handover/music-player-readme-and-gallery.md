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
2.  The Undo and notice pill takes the inverse colours in both apps on main
    (merge `3f157cb95c`,
    2026-12-04T09:29:05-05:00;
    D8 and D117 as amended on 2026-12-04;
    each app's README says which roles the pill takes and why).
    Its Undo control's layer takes the label's colour,
    as Material 3's snackbar does,
    so the pressed label holds AA for every swept accent,
    and its focus ring takes the inverse primary near and the inverse surface around it.
    The second round ended at its wall-clock limit before it sampled the focused ring in the running desktop app;
    the rendered tests read the ring's bands,
    and that running-app sample is still not done.
    The recapture runs in the coverage worktree,
    which merged main as `999e630fda`:
    the desktop sessions `two-pane-light`,
    `two-pane-dark`,
    `trash-light` and `trash-dark`
    and the Android sessions `fold-cover-light`,
    `fold-cover-dark`,
    `fold-cover-trash-light` and `fold-cover-trash-dark` are shot again,
    and the four Android notice images are being encoded with `avif -- --only`.
    The desktop captures showed a defect:
    the pill's message text sits 6.5 px above the centre of its controls,
    because its two-line text box sits at the top of the 48 px row
    (measured with `magick -trim` on `desktop-trash-two-pane-dark.png`).
    Branch `fix/music-player-desktop-app-the-pill-message-is-centred-beside-its-controls`
    (worktree `.claude/worktrees/music-player-desktop-pill-message-centred-beside-its-controls-2026-12-04`)
    fixed it with a guard test shown failing first
    ("centred at 753.5 px and its dismiss control at 760 px,
    6.5 px apart"),
    merged as `59047b2eb8`;
    on the new captures the text,
    the `Undo` label and the dismiss glyph share one centre and the pill is still 48 px tall.
    Those runs also met a defect of the gallery tool:
    `capture:desktop -- --only <session>` writes `captures.json` with only the images it shot,
    so four session runs left a record of one image,
    `avif -- --only` found the other notice images missing ("searched 0 images"),
    and `doc/captures.md` lost every other desktop entry;
    the Android capture keeps the entries it did not shoot.
    Round `music-player-readme-gallery-desktop-capture-of-one-session-keeps-the-other-images-2026-12-04`
    (unit `pi-music-player-readme-gallery-desktop-capture-of-one-session-keeps-the-other-images-2026-12-04`)
    fixes the tool.
    Meanwhile the coverage worktree shoots every desktop session again and encodes every desktop image with `avif -- --only`,
    so each desktop entry of `doc/captures.md` describes the PNG its AVIF was made from
    (logs in `~/temp/agent/music-player-notice-recapture-after-the-inverse-pill-2026-12-04-scratch/keep/`).
    Then it refreshes the README links as next action 3 says,
    checks that `doc/captures.md` changes only where its images changed,
    merges,
    and is removed.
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
    `no-await-in-loop`).

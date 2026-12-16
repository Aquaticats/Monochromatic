# Round 041 of 098 documentation review issues, read against today's tree

Note 2026-12-15T19:44:05-05:00:
`package/hall-monitor/daemon` is now `package-paused/hall-monitor/daemon`
(paused 2026-11-16).

This file records the verdict,
evidence,
real run state and lost class for the 20 `documentation` issues of round 041 of 098,
read against `origin/main` at `1f7097afb2f5ca59a361bfb95dc2de61d7bf0ab7`.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

- `holds` 18
- `no longer holds` 2
- `cannot tell` 0

## Entries

### Issue 3656

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/session.rs:254` through `:257` still says the setting must load
`with the setting off.`,
while `package/music-player/desktop-app/src/session_record.rs:134` sets `auto_play_on_select: true`
for `StoredSession::default`,
`session_record.rs:152` sets it true for `Session::default`,
`session_record.rs:71` says `On when the file has no such field.`,
and `session_tests.rs:157` asserts `loaded.auto_play_on_select` after loading a file without the field.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The Why line states behavior opposite to the tested default,
so a reader who codes or tests against it gets the wrong result.

### Issue 3658

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/session.rs:225` still reads
`/// Writes only the current session shape to the app config directory.` directly above the doc of `load_templates`,
which at `:231` through `:234` only reads the session and returns the two template texts.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The first doc line,
which documentation tools use as the summary,
tells a reader that `load_templates` writes while it only reads.

### Issue 3659

Verdict:
`no longer holds`.
Evidence:
commit `51f8315497` moved the ICO field comments onto their own lines;
`package/ssg/aquati.cat/src/build/ico.ts:91` now holds
`/* Reserved field is zero; the type field declares this container an ICO. */` above `header.writeUInt16LE` at `:92`,
and the other writes each have their comment on its own line above them,
at `:96` and `:106` and `:111` and `:116` and `:121` and `:126` and `:131` and `:134`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The finding was comment placement under rule `TD4`;
every comment still explains its write and nobody was misled.

### Issue 3660

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/output_pipewire.rs:807` still renders the What line for `process_data` with only
`let process_data = ProcessData { consumer, channels: channels_usize, scratch: Vec::new(), playing: Arc::clone(&self.playing), worker: self.worker.clone() };`,
while the statement at `:822` through `:830` also passes `meter: Arc::clone(&self.meter),` at `:828`
and `draining: Arc::clone(&self.draining),` at `:829`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment claims to show the statement but omits two fields the callback reads,
so a reader learning the callback state from it gets the wrong state.

### Issue 3664

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/template_model.rs:318` still builds the `mi` parameter description as
`format!("Field: one of {}.", field_modes(&track_template_fields()))`,
which names only the seven track fields,
while `package/music-player/desktop-app/src/template_help.rs:160` through `:161` replaces that description for `FunctionName::Mi`
with `format!("Field: one of {}.", field_modes(fields))` built from the current template's field list.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stale text is dead because the help path overwrites it for `mi` on every surface,
so no user of the help sees it;
only a future consumer of the table would.

### Issue 3665

Verdict:
`holds`.
Evidence:
`package/ssg/aquati.cat/src/lib/content.ts:5` still reads
`` an inline parser backed by the `yaml` package, validates with Zod, and ``,
while `content.ts:21` imports `* as v from 'valibot'`
and `content.ts:275` validates with `v.parse(`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The module header names the wrong validation library,
so a reader who relies on it reasons about Zod where the code runs Valibot.

### Issue 3668

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/ui_overlays_model.rs:72` still says the pane shows once the library is loaded and holds no tracks,
and the pseudocode at `:79` reads
`const firstRunView = (s: ScreenState): FirstRunView | null => s.loaded && s.names.length === 0 ? copy : null;`,
but `:82` returns `None` only when `!state.names.is_empty() && !state.reading`,
and `package/music-player/desktop-app/src/ui_screen_update.rs:212` sets `state.reading = true` on `Update::Reading` before the queue replaces the names.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The doc and pseudocode say the pane never shows over a populated list,
while the code deliberately shows the Reading pane over the old list.

### Issue 3674

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/ui_templates.rs:100` through `:101` still says `playing_subtitle` returns
`None when the template does not apply.`,
while `:116` through `:123` trims a `TemplateResult::Shown(line)` and returns `None` when the trimmed line is empty,
`package/music-player/desktop-app/src/template_eval.rs:405` returns `TemplateResult::Shown(output)` for any error-free evaluation including empty output,
and the caller at `package/music-player/desktop-app/src/ui_screen_view/projection.rs:341` falls back to `content.deck.subtitle.clone()` on `None`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A template that applies and renders an empty line yields `None` and gets the position fallback,
the opposite of the documented rule that only a non-applying template falls back.

### Issue 3678

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/duration_probe.rs:44` still shows the pseudocode
`return track?.numFrames && track.sampleRate ? track.numFrames / track.sampleRate : null;`,
while the Rust at `:89` accepts any present frame count with `let frames = track.num_frames?;`
and `frames_to_secs` at `:105` through `:112` returns `Some(0.0)` for zero frames at a nonzero rate.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A zero-frame container shows a 0:00 length in the library rows where the documented behavior leaves the length absent,
so the doc misstates the result.

### Issue 3682

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/first_run.rs:4` still reads `The three first-run screens`,
the enum pseudocode at `:70` still reads `type FirstRunState = "DECLINED" | "SYSTEM_NO_AUDIO" | "FOLDER_NO_AUDIO";`,
and the `ALL` pseudocode at `:99` lists the same three,
while the enum at `:73` through `:87` declares five variants including `NoFolderOpen` and `Reading`,
and `ALL` at `:101` through `:107` holds five entries.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The header and both pseudocode blocks describe three states where the code has five,
so a reader following them models the state set wrongly.

### Issue 3684

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/first_run.rs:256` through `:266`,
the block that says `` `folder_no_audio_copy` builds the folder no-audio copy, ``
is still immediately followed with no blank line by the block at `:267` through `:278` that starts at
`:268` with `fn no_folder_open_copy() -> FirstRunCopy.`,
so both runs of doc comments attach to `fn no_folder_open_copy` at `:279`.
The later block at `:292` through `:305` now also documents `folder_no_audio_copy` at `:306`,
so the issue's claim that it is undocumented is stale,
but the stray block still sits above the wrong function.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Rustdoc and a reader attach the folder no-audio copy description to `no_folder_open_copy`,
describing the wrong function.

### Issue 3686

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/folder_index.rs:8` still says `Playback order follows the same list.`,
while `package/music-player/desktop-app/src/queue.rs:17` says `InOrder plays the page in load order`,
`folder_index.rs:257` orders names with `collation_key`,
`package/music-player/desktop-app/src/folder_rail.rs:221` through `:230` lowercases and strips combining marks without number awareness,
and `package/music-player/desktop-app/src/scan_stream.rs:105` sorts the scanned sibling names with `natural_cmp`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
For numbered folder names the picker flat list puts the Disc 10 group before Disc 2 while In order playback follows natural order and plays Disc 2 first,
so the visible order disagrees with what plays.

### Issue 3687

Verdict:
`holds`.
Evidence:
`package/hall-monitor/daemon/src/infra/blackdetect.ts:12` still reads
`@mutates jpegBuf through the child process's writable stdin stream`,
while `isBlackFrame` at `:38` only passes `stdin: jpegBuf` to `runFfmpeg`,
and `package/hall-monitor/daemon/src/infra/ffmpeg-runner.ts:113` through `:114` calls `proc.stdin.end(stdin,)`,
which reads the buffer without changing it.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The annotation departs from rule `JCH` for an effect that does not exist,
while `isBlackFrame` returns the correct verdict and changes no property of the buffer.

### Issue 3688

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/keymap.rs:258` still shows the three-stage pseudocode
`return composingOrPopupAction(request) ?? tableAction(request) ?? ownerAction(request);`,
while the body at `:261` through `:272` calls `list_letter_action(request)` at `:268` between `table_action` and `owner_action`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The pseudocode omits the list-letter stage,
so a reader would expect a plain letter in the folder list to reach `owner_action` instead of jumping to the matching folder.

### Issue 3690

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/keymap.rs:312` through `:315` still shows only the Escape check and
`return popupBinding(request)?.action ?? "owner";`,
while the body at `:321` through `:328` returns `ShortcutAction::IgnoreRepeat` when `request.repeat && !binding.repeats` at `:322` through `:323`
and falls through to `menu_access_action(request).unwrap_or(ShortcutAction::Owner)` at `:328`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The pseudocode omits the repeat guard and the menu-access fallback,
so a reader models held popup keys and access letters with the wrong behavior.

### Issue 3691

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/keymap_bindings_lookup.rs:97` still shows the pseudocode
`const popupBindingMatching = (r: ShortcutRequest) => BINDINGS.find(b => b.menu && matches(b, r));`,
while the body at `:99` through `:108` also requires `request.route == crate::keymap::KeyRoute::Player` at `:103`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The pseudocode omits the player-page route guard,
so a reader expects menu-marked rows to fire on pages where the code never matches them.

### Issue 3693

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/lib.rs:132` still teaches
`` `#[cfg(target_os = "linux")]` is a CONDITIONAL-COMPILATION attribute ``
whose item is compiled only on Linux,
while the attribute actually below at `:148` is `#[cfg(all(target_os = "linux", not(feature = "alsa-fallback")))]`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The tutorial states the wrong condition,
so a reader believes every Linux build gets the PipeWire module when Linux builds with `alsa-fallback` skip it.

### Issue 3694

Verdict:
`no longer holds`.
Evidence:
commit `9bd54516b0` regenerated the manifest and changed the URL to the canonical spelling;
`package/linter/monochromatic-lint/package.json:15` now reads
`"url": "https://github.com/Aquaticats/Monochromatic.git",`,
matching `package/linter/monochromatic-lint/Cargo.toml:8` and the homepage at `package.json:18`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The old spelling resolved through GitHub's rename redirect while it stood,
and the present URL matches `Cargo.toml`,
so no user met a broken link.

### Issue 3695

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/list_focus.rs:111` through `:113` still says
`` a page key moves by `page` entries, and a ring that is not on a valid entry starts at the first one. ``,
while `:132` through `:136` returns `last` for an invalid ring on `ListMove::End` or `ListMove::PageDown`,
and `:138` clamps with `let page_steps = page.max(1);`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The doc predicts a no-op for page 0 and a first-entry start on End from an invalid ring,
both opposite to the tested code.

### Issue 3697

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/list_focus.rs:183` still shows
`labels.findIndex(label => label?.toLowerCase().startsWith(letter.toLowerCase())) ?? null;`,
where `findIndex` returns `-1` on a miss and nullish coalescing does not fire on `-1`,
while the Rust at `:190` through `:195` returns `None` on a miss.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The pseudocode returns `-1` instead of `null` on a miss,
so a reader following it models a sentinel the Rust contract does not return.

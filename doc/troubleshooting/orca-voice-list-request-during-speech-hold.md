# Orca stalled after a page title when the recording module dropped LIST VOICES during a hold

## Symptom

In a `--screen-reader orca` session with Chromium or Electron,
Orca spoke `Screen reader on.` and the page title,
then stopped speaking.
The next focused control was never announced,
and `speech` returned only the records already written.
Orca's debug log ended speech work at:

```text
05:40:30.618348 - SPEECH DISPATCHER: Searching for language='en' dialect='GB' variant='None'.
```

The accessibility tree still answered later reads,
so the app was connected and the hang was inside Orca's speech path.
The same page focused control was spoken when Orca's automatic language switching was off.

## Root cause

Orca asks for the synthesis voice list inside speech generation.
In `/usr/lib/python3.14/site-packages/orca/speechdispatcherfactory.py:571`,
`get_voice_families_for_language` calls:

```python
# /usr/lib/python3.14/site-packages/orca/speechdispatcherfactory.py:569-571
language_with_dialect = f"{language}-{dialect}" if dialect else language
try:
    voices = self._client.list_synthesis_voices(language_with_dialect, variant)
```

Speech-dispatcher answers `LIST VOICES` by asking the output module.
The recording module in `package/nested-wayland-session/cli/src/speech_recording_module.rs`
answered `LIST VOICES` in its main loop,
but while it held a spoken message in `handle_speak` it read the module pipe with
`recv_timeout` and ignored every command except `STOP`,
`PAUSE` and `QUIT`:

```rust
match receiver.recv_timeout(remaining) {
    Ok(Ok(line)) => match command_word(&line) {
        "STOP" => { /* ... */ }
        "PAUSE" => { /* ... */ }
        "QUIT" => { /* ... */ }
        _other => {}
    },
    // ...
}
```

The `LIST VOICES` request arrived during the hold for the title,
was discarded by `_other => {}`,
and speech-dispatcher waited for the module's reply while Orca waited for its voice list.
The focus event for the button stayed behind that blocked call.
With Orca's `speech/auto-language-switching` default `True`,
Chromium's accessible content language (`en-GB` in the measured run) triggered this path;
Firefox reports no content language in the same test and does not trigger it.

The module now answers `LIST VOICES` during a hold as well as between messages.
`package/nested-wayland-session/cli/src/speech_recording_module/speaking_a_message_and_logging_events.rs`
replies with `VOICE_LIST_REPLY` from `handle_speak` when the command starts with `LIST VOICES`.

## Verification

Versions measured on 2026-12-22:
Orca 51.2,
speech-dispatcher 0.12.1,
Chromium 159.0.8154.112 (Arch package),
Helium 0.23.4.1 (Chromium 159),
Electron 44.11.2.

The harness starts the real session binary with a local `data:` page whose button has autofocus,
then reads `speech` over the control socket:

```sh
# /home/user/Monochromatic/.claude/worktrees/nested-wayland-orca-browsers-electron/package/nested-wayland-session/cli
monochromatic-nested-wayland-session --headless --gpu software --screen-reader orca \
  --socket "$XDG_RUNTIME_DIR/nws-probe.sock" -- \
  chromium --ozone-platform=wayland --user-data-dir=/tmp/nws-profile --no-sandbox \
  --disable-gpu --proxy-server=http://127.0.0.1:9 'data:text/html,<title>Orca Browser Page</title><button autofocus>Speak Target</button>'
```

Before the module answered during a hold,
the failing catalog used Orca's default `auto-language-switching=true`:
the same page produced only `Screen reader on.` and `Orca Browser Page - Helium`,
while the Orca debug log stopped at the `Searching for language='en' dialect='GB'` line
and no further `SPEECH OUTPUT` line appeared during the 90-second run.

After the module answered during a hold,
the Chromium and Electron pages spoke the page title and the focused button
with the default `auto-language-switching=true`;
Orca splits the button name and role at the voice change between them,
as recorded in
[`orca-automatic-language-switching-splits-a-name-and-role.md`](orca-automatic-language-switching-splits-a-name-and-role.md).
The unit test `a_voice_list_request_during_a_hold_is_answered` in
`package/nested-wayland-session/cli/src/speech_recording_module_tests.rs`
sends `LIST VOICES` during a 2000 ms hold and checks for `200 OK VOICE LIST SENT` before the hold ends.

## Verified fix

The recording module answers `LIST VOICES` both between messages and during a hold,
so Orca's automatic language switching no longer waits for a reply that never comes.
The default Orca keyfile now only disables sound and braille;
`auto-language-switching` keeps its Orca default.
`--screen-reader-settings PATH` can still override any key for a deliberate test.

Tradeoff:
the recording module reports one voice,
`en-US`,
so Orca's language switching selects the module's only voice.

## What does not work

- Waiting longer does not recover the stall:
  the speech read returns only the first records,
  and Orca's next voice search remains blocked.
- Adding `--force-renderer-accessibility` alone does not avoid the path;
  the failure reproduces with that flag and without it.
- A page with matching content language is not a fix:
  the call happens for any non-empty content language while the switch is on.

## Upstream filing decision

Nothing to file upstream.
Orca's voice-list query is intentional for automatic language switching,
and speech-dispatcher's module protocol expects an answer during a hold.
The missing answer was in this repository's recording module,
not in Orca or speech-dispatcher.
The six filing constraints therefore fail at constraint 1 (not upstream's fault);
no draft is kept.

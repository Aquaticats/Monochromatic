# Orca automatic language switching splits an accessible name and role into separate speech records

## Symptom

With Orca's default automatic language switching enabled,
Chromium and Electron show the focused button as two adjacent speech records:
`Speak%20Target` and `button`,
instead of the single record `Speak%20Target%20button`.
The page title is still spoken,
and speech continues past it,
so the title stall is gone.

Orca's debug log shows a voice change between the name and the role:

```text
SPEECH GENERATOR: Final voice is {'established': 'False',
 'family': "{'dialect': 'US', 'lang': 'en', 'name': 'recorder'}",
 'voice-type': 'default'}
SPEECH GENERATOR: Final voice is {'established': 'False',
 'family': '{}',
 'voice-type': 'system'}
SPEECH: New voice {'established': 'False', 'voice-type': 'system'} != active voice
```

Orca then sends two SPEAK commands to speech-dispatcher,
so the recording module records two utterances.

## Root cause

Orca's speech presenter splits a phrase at a voice change
(`orca/speech_presenter.py`,
`_speak_list`).
The accessible name uses the default voice;
with automatic language switching on,
Orca's language lookup selects the recording module's voice `recorder` for `en-US`.
The accessible role,
`button`,
uses the system voice,
whose family is empty,
so the two voices differ.

With automatic language switching off,
the name voice kept an empty family and both parts stayed in one utterance.
The recording module itself did not drop a message:
it answers `LIST VOICES` and records both SPEAK commands.

## Verification

Measured on 2026-12-22:
Orca 51.2,
speech-dispatcher 0.12.1,
Electron 44.11.2,
Chromium 159.0.8154.112 in the `verify.container` image,
with the session default Orca keyfile.

Before the `LIST VOICES` answer was added and with `auto-language-switching=false`,
`speech` returned one record `Speak%20Target%20button`.
After the answer was added and the keyfile workaround was removed,
`speech` returned `Speak%20Target` and `button` as consecutive records,
and the page title still appeared before them.

## Verified workarounds

`package/nested-wayland-session/cli/tests/orca_browser_support/mod.rs`
joins adjacent speech record texts with `%20` when building the transcript.
A phrase spoken across consecutive records still matches the existing
`Speak%20Target%20button` assertion,
any intervening record breaks the match,
and the tests keep the same expected title and focused control strings.

Tradeoff:
the transcript in failure messages shows `%20` at record boundaries,
and the assertion accepts a phrase split at a voice change without requiring one utterance.

## What does not work

- Setting `speech/auto-language-switching=false` in the default Orca keyfile is removed:
  the session keeps Orca's default language switching,
  and the module answers its voice list requests.
- Waiting longer does not merge the two records:
  Orca sends both SPEAK commands and the module records each one.

## Upstream filing decision

Nothing to file upstream.
Orca intentionally splits speech at a voice change,
and the recording module reports one voice for `en-US`.
The six filing constraints fail at constraint 1 (not upstream's fault);
no draft is kept.

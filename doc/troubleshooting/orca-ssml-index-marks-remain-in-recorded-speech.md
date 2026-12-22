# Orca 51.2 sends SSML index marks that speech-dispatcher passes through to output modules

## Symptom

Recorded speech from a private `speech-dispatcher` used by Orca 51.2 contains
unspoken markup around the words:

```text
<mark name="0:3"/>Yes <mark name="4:10"/>button
```

after the outer `<speak>` wrapper was removed.
Assertions on the spoken text `Yes button` fail on the tags.

## Root cause

Orca's speech-dispatcher backend wraps every string in SSML with index marks in
`/usr/lib/python3.14/site-packages/orca/speechdispatcherfactory.py:334-343`:

```python
ssml = SSML.markup_text(text, SSMLCapabilities.MARK)
```

and switches the connection to SSML data mode in
`/usr/lib/python3.14/site-packages/orca/speechdispatcherfactory.py:166`.
`speech-dispatcher` forwards the SSML message,
including Orca's `<mark name="start:end"/>` tags,
to the output module unchanged.
The recording module's cleanup in
`package/nested-wayland-session/cli/src/speech_record_log.rs` removed speech-dispatcher's
`<mark name="__spd_N"/>` markers only,
so Orca's marks stayed in the recorded text.

## Verification

Versions:
Orca 51.2 (rev `41ae4a543`),
`speech-dispatcher` 0.12.1.

The unit test
`speech_record_log::tests::delivered_text_is_cleaned_to_the_spoken_words`
checks
`clean_delivered_text("<speak><mark name=\"0:3\"/>Yes <mark name=\"4:10\"/>button</speak>") == "Yes button"`.
The real Orca integration test reads the speech over the control socket and asserts
`Yes%20button` in the transcript.

Working catalog:
removing every `<mark name="..."/>` tag before storing the utterance leaves
`Screen reader on.`,
`Question dialogue dialog`,
and `Yes button` in the records.

Failing catalog:
removing only `<mark name="__spd_` markers leaves Orca's
`<mark name="0:3"/>` tags in the record and breaks spoken-text assertions.

## Verified workarounds

`package/nested-wayland-session/cli/src/speech_record_log.rs` removes any
`<mark name="..."/>` element up to its `/>`
while keeping the rest of the text and then decodes text-mode entities.
Tradeoff:
a client that speaks literal SSML markup loses its index marks from the record,
which is intended because those tags are not spoken words.

## What does not work

- Matching only the speech-dispatcher `__spd_` prefix,
  which leaves Orca's numeric marks in place.
- Asking Orca to use plain-text data mode,
  which would change Orca's behavior in the host and lose its index marks.

## Upstream filing decision

Nothing to file.
The markup is Orca's intentional SSML output,
`speech-dispatcher` forwards it by protocol,
and the recording module at this repository's boundary strips the index marks.

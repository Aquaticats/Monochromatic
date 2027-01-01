# play-session

Shared playback session record,
stored names,
defaults,
tolerant reading and start-place rules for the desktop and Android music players.

The desktop player reads and writes its `session.json` through `play_session::desktop`.
Android keeps its values in its own preference files and calls the crate's UniFFI surface for
the same record fields,
defaults,
refused-value fallbacks and start-place decisions;
its platform storage and Android Keystore sealing stay in the app.

Status:
unapproved and non-final.
The crate holds the shared session rules;
checks and measurements live in the round's report.

## Public surface

- `desktop::Session` and `desktop::PlaceByHash` hold the desktop file record and write the same
  JSON names and defaults as version 0.2.1-alpha.6.
- `desktop::parse_json(text, largest_megabytes)` reads every field separately;
  one broken field
  falls back to its own default and is logged,
  leaving the others whole.
- `text_size::TextSizes` and `text_size::size_or_default` hold the four desktop text sizes and
  their limits and fallbacks.
- `stored::stored_or_automatic`,
  `stored::stored_or_full`,
  `stored::resolve_position`,
  `stored::resolve_app_volume` and `stored::resolve_memory_limit` hold the stored-field rules.
- `restore::choose_place`,
  `restore::whole_seconds` and `restore::resumption_for` hold the
  Android start-place and Play-request song rules.
- The `uniffi` feature exports the Kotlin record and functions Android calls.

## Development

```sh
cargo nextest run --all-features
cargo clippy --release --all-targets --all-features -- -D warnings
```

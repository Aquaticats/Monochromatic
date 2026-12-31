# play-queue

Shared play queue for the desktop and Android music players.

The desktop music player used to keep its queue,
playback modes,
page scope and just-in-time shuffle in `package/music-player/desktop-app`.
This crate is now the single owner of that model.
The desktop app depends on it by path.
Its optional `uniffi` feature exports the queue to Kotlin through UniFFI's JNI backend,
and Android plays from the same answers in a few batch calls;
its own queue copy is gone.

Status:
unapproved and non-final.
The crate holds the shared queue model and the UniFFI surface;
checks and measurements live in the round's report.

## Public surface

- `Scope` holds load-order positions as stretches,
  so a page or a sequential order of a million songs stays one stretch.
- `Pages` holds a list's pages with their stable identities (`folder:<name>`,
  `root:<letter>`,
  `root:#`) and a sorted start table that finds a track's page by halving.
- `PlayQueue` owns the cursor,
  the playback mode,
  the displayed page scope,
  the sequential order or shuffle history,
  and the pending peek:
  `new` / `with_rng_seed`,
  `install`,
  `clear_selection`,
  `set_playback_mode`,
  `set_page` / `set_page_scope`,
  `play_index`,
  `move_cursor_to`,
  `restore_index_preserving_page`,
  `current_index`,
  `advance`,
  `peek_next`,
  `peek_worth_reading_ahead`,
  `prev`,
  `first_in_scope`,
  `rewind_scope`,
  `playback_order_len`,
  `playback_order_revision`,
  `playback_order_range` and `page_scope`.
  Reading ahead draws one shuffle pick and keeps it pending outside the history,
  so the published order does not grow;
  a peek repeated returns the same track,
  and changing the folder in Shuffle the folder drops the pending pick and restores the random state it consumed.
- `PlaybackMode` stores the names `repeat`,
  `in_order`,
  `shuffle_page` and `shuffle_all`;
  an unknown or empty stored name gives In order.
- `uniffi_ffi::SharedPlayQueue` (feature `uniffi`) wraps the pure queue in one lock,
  exports the mode,
  page,
  cursor and shuffle operations,
  and installs a whole library through `install_pages(track_count, pages)` in one call.
  `QueuePage` carries one page's identity and indices,
  `playback_order_range(start, count)` hands out a window of the order in one call,
  and `playback_order_range_packed(start, count)` hands it over as four little-endian bytes a slot so a large order crosses without boxed numbers.
  Free `playback_mode_stored_name` and `playback_mode_from_stored_name` keep the stored names in one place.

## Development

```sh
cargo nextest run --release
cargo clippy --release --all-targets --all-features -- -D warnings
```

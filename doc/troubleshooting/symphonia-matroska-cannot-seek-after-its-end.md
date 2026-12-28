# symphonia 0.6.1 cannot seek in a Matroska file once it reached the end

Note added 2026-12-27 (**Written by Claude**):
mended in our fork:
its `main` seeks again after its end,
so the player no longer opens a Matroska reader again after its end;
the makers' version still has it.

## What happens

After `next_packet` has answered that a Matroska or WebM file has no packets left,
a seek fails or the next read fails with
`DecodeError("mkv (ebml): the element is not an ancestor of the current element")`.

Other containers the music player reads (WAV,
FLAC,
MP3,
Ogg,
MP4 after its own reopen) seek back after their end.

It was met by `a_seek_starts_at_the_place_asked_for`,
which decodes a track to its end and then seeks back
(`package/music-player/desktop-app/src/decode_seek_tests.rs`,
fixtures `seek.mka` and `seek.webm`,
2026-12-27).

## Why

In `symphonia-format-mkv` 0.6.1,
the EBML iterator stands at the end of the segment when `next_packet` returns none.
`seek` calls `next_element` and `seek_track_by_ts_atomic`,
which expects the iterator inside the segment's cluster hierarchy.
At the end the ancestor check in `pop_elements_upto` fails.

## Workaround

Both apps' `SymphoniaSource` (`decode.rs`) remember that the end was reached.
A seek after that takes the byte stream back from the reader (`into_inner`),
rewinds it and probes it again (`reopen_after_the_end` in `decode_seek.rs`).
It costs reading the container's header again,
only for a seek that follows the end of a Matroska track.
Remove it when a symphonia release seeks again after its end:
take the reopen out and the tests above still pass.
No upstream report was filed.

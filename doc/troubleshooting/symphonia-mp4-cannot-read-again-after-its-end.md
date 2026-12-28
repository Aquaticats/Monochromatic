# symphonia 0.6.1 cannot read an MP4 again once it reached the end

Note added 2026-12-27 (**Written by Claude**):
mended in our fork:
its `main` reads again after its end,
so the player no longer opens an MP4 reader again after its end;
the makers' version still has it.

## What happens

After `next_packet` has answered that an MP4 (`.m4a`) file has no packets left,
a seek succeeds,
and the next `next_packet` fails with `DecodeError("isomp4: no atom pending read")`.
Every later read fails the same way.
Other containers the music player reads (WAV,
FLAC,
MP3,
Ogg) read again after a seek.

It was met by `a_seek_starts_at_the_place_asked_for`,
which decodes a track to its end and then seeks back
(`package/music-player/desktop-app/src/decode_seek_tests.rs`,
fixtures `seek.aac.m4a` and `seek.alac.m4a`,
2026-12-23).

## Why

In `symphonia-format-isomp4` 0.6.1,
`next_packet` in `demuxer.rs` calls `seek_atom_end` when no sample is left.
That takes the atom iterator's pending atom (`atoms/mod.rs`).
Reading a sample afterwards goes through `read_raw_boxed_slice_exact`,
which refuses when there is no pending atom.
`seek` does not put one back.

## Workaround

Both apps' `SymphoniaSource` (`decode.rs`) remember that the end was reached.
A seek after that takes the byte stream back from the reader (`into_inner`),
rewinds it and probes it again (`reopen`).

It costs reading the container's header again,
only for a seek that follows the end of an MP4 track.
Remove it when a symphonia release reads again after its end:
take `reopen` out and the tests above still pass.
No upstream report was filed.

# monochromatic-file-read-ahead

Reads a file into memory ahead of whoever reads it,
on a thread of its own.

It is for a program that must not stall when a drive is slow or silent:
a cloud or phone mount,
a network share,
a disk that has spun down.
Bytes that are already in memory are given without asking the drive.
A byte that is not there yet is still waited for,
and this crate puts no time limit on that wait.

It is not published to a registry.
The desktop music player uses it by path.

## Use

```rust
//! Read a file through the memory that is filled ahead of it.
// example/read-ahead.rs

/// Import the held file and what it reads from.
use monochromatic_file_read_ahead::{
    Drive,
    HeldFile,
};
/// Import the reading interface.
use std::io::Read;

/// The first four bytes of the file at `path`.
fn first_bytes(path: std::path::PathBuf) -> std::io::Result<[u8; 4]> {
    let held = HeldFile::start(
        // Opens on the reading thread: opening can take as long as reading.
        Box::new(move || Ok(Box::new(std::fs::File::open(path)?) as Box<dyn Drive>)),
        // The room in bytes.
        64 * 1024 * 1024,
        // No sign to raise while the drive is read.
        Box::new(|| Box::new(())),
    );
    let mut reader = held.leading_reader();
    let mut bytes = [0; 4];
    reader.read_exact(&mut bytes)?;
    Ok(bytes)
}
```

- `HeldFile::start` takes an opener of a `Drive`,
  the bytes of room
  and a `RaiseSign`,
  and returns at once.
  An ordinary `File` is a `Drive`.
- `leading_reader` gives the reader whose place the thread reads ahead of.
  `reader` gives one that waits for what it asks and does not move what is read ahead.
  Both are `Read` and `Seek`,
  and `size` gives the file's size.
  `Seek` to a place does not wait for its bytes,
  but a seek from the end waits for the file to be open.
- `readiness` says whether the leading reader would wait for its next bytes:
  `Ready`,
  `Waiting`
  or `Failing`.
  `Waiting` means they are still being read,
  `Failing` that a read of them answers an error at once.
  It never waits for the drive.
  `wake_on_news` names one thread to unpark when a piece arrives or a read fails.
- `allow` changes the room and whether to read ahead at all;
  `set_room_bytes` changes the room alone.
- `is_whole`,
  `is_spent`,
  `held_bytes` and `stamp` tell what is held,
  without waiting for the drive.
- `has_nothing_to_read` says whether the reading thread has no piece to read now.
- `downgrade` gives a `WeakHeldFile`,
  which does not keep the file held,
  so a program can list its held files and share them.
- `RaiseSign` is called before the thread opens the file
  and each time it starts to read again,
  and what it returns is dropped when there is nothing to read
  or a read failed.
  A piece that keeps failing is tried again at most about once a second,
  and raises the sign for each try.
  A program that has other readers of the same drive can make them step aside meanwhile.

## Letting a file go

`let_go` ends the reading for every holder of the file and closes it on the drive,
for a drive that is about to be ejected.
Pieces already held can still be read;
asking for another is an error.
A read the system has not answered keeps the file open until it is answered.

A reader made by `leading_reader_that_can_be_interrupted` ends its wait for a missing piece
when `interrupt_waiting_readers` is called,
with a `WouldBlock` error
(never `Interrupted`,
which `read_exact` and decoders answer by reading again at once);
the file is not spent,
and `let_readers_wait_again` lets a later read wait as before.
Ordinary readers keep waiting.

## Memory

A file is kept in pieces of `PIECE_BYTES`.
The room is counted in whole pieces and is never less than `FEWEST_PIECES`,
even when a smaller number of bytes is given.

- A file that fits is read whole.
  Its drive is then closed,
  so it does not keep a volume busy.
- A file that does not fit keeps what lies ahead of the leading reader and one piece behind it.
- When a new piece arrives and there is too much,
  pieces well behind the leading reader go first,
  then those farthest ahead.
  A piece a reader is waiting for stays,
  so many readers waiting at once can hold more than the room.
- The piece being read from the drive is allocated on top of the room until it is put away.
- A smaller room given to `allow` takes effect when the next piece arrives,
  not at once.
- Which pieces are held is also kept as runs of neighbouring pieces,
  so the next missing one is found at once however long the file is.
  A file read front to back is one run.
  A file of 4 GB has 32,768 pieces,
  and with every other one held this record is under 1 MiB.
- The memory is freed when the last `HeldFile` and reader of the file are dropped,
  and the reading thread has ended.

The room is per held file.
A program that holds several files divides its memory between them itself.

## Order

Every reader has a place of its own and gets the file's bytes in the order it asks.
The drive is asked for one piece at a time:

1.  what the leading reader is waiting for;
2.  the piece at the leading reader's place and the one after it,
    and then the reserve:
    up to eight pieces from that place
    (fewer in a small room,
    and none known to fail);
3.  what another reader is waiting for;
4.  the rest ahead of the leading reader,
    and then,
    when the whole file fits,
    the rest from the start;
5.  with nothing else to read,
    a piece that failed before,
    the one tried the fewest times first.

With reading ahead turned off by `allow`,
only what readers wait for is read.
While the file is not changed and the pieces stay held,
each piece is read from the drive once,
however many readers there are.

## Threads

Each held file has one thread,
named `read-ahead`,
which opens the file and reads it.
The handles and readers can be used from other threads;
`read` blocks the calling thread while its piece is missing.
No lock is held while the drive is read.
When the system gives no thread,
the file fails like one that does not open.

The thread ends when nobody holds the file.
A thread inside a call to the drive ends after that call returns,
and one waiting before a retry ends at once.

The drive,
the opener and the sign must not panic:
the reading thread would end,
and readers waiting for a piece would wait for ever.

## When the file or the drive fails

- The file does not open:
  every read and `size` answer the opening error,
  and `is_spent` is true.
- The file changes:
  the size and the modification time are compared with those at opening after each piece.
  When either differs,
  that piece is thrown away and nothing more is read.
  What is already held is still given,
  and it is the older file's bytes.
  A read of anything else fails.
  A change that keeps both size and time is not noticed.
- The file is cut off:
  a read that ends before the size promised counts as a change.
- A file held whole:
  its drive is closed,
  so a later change is not noticed here.
  Compare `stamp` with `Stamp::of` the file's metadata before using it again.
- A read fails:
  the thread tries the piece again,
  after a tenth of a second at first,
  doubling up to one second,
  for as long as the file is held.
  A reader waits through the first tries,
  so a drive that stumbles once or twice,
  and quickly,
  costs no one an error.
- A piece is known to fail:
  after three tries of it have failed,
  or sooner when the failed tries took about a second together,
  with no read of the drive answering between them.
  A drive that refuses quickly is told about three tenths of a second after the first try,
  one that takes seconds to refuse (a bad sector of a disk) after its first refusal.
  A reader waiting for it then gets the error,
  a later reader of it gets the error at once,
  and `readiness` answers `Failing` where it is the first missing piece ahead.
  The thread goes on trying it.
  Any piece that arrives ends this for every piece.
- **A pause after a failed read** ends early
  when there is another piece to read that is not known to fail,
  such as the one at a place just sought.
- The drive gives no answer:
  the reading thread stays in that call.
  Held pieces are still given.
  A reader of a missing piece waits,
  with no time limit,
  and `readiness` answers `Waiting`.
  A program that must stay responsive asks `readiness` before it reads.

## License

LGPL-3.0-or-later.
The license texts are in `LICENSES/`.

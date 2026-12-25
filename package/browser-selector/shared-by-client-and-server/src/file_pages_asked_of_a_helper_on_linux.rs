//! The conversation over a pipe between the picker server and a helper program that holds file pages
//! in memory for it:
//! a request names parts of files by device,
//! inode,
//! path,
//! offset and length,
//! and an answer says how many bytes the helper locked and why it held less.
//!
//! The format is a length-prefixed binary list of numbers and bytes,
//! written and read only by the two programs of this package:
//! the server writes a request and reads answers,
//! the helper reads a request and writes answers.

/// The standard library's input and output.
/// What:
///     `io` carries `Read`,
/// `Write`,
/// `Result` and `Error`;
///     its sibling `std::net` is for sockets rather than a pipe.
/// Why:
///     Both ends of the conversation can fail to read or write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;

/// What:
///     The bytes the helper reads are a request's count of ranges.
/// `u32` is a 32-bit unsigned whole number,
///     the sibling of `usize` and `u64`;
///     a count of ranges in one request never needs more.
/// Why:
///     Capping the count keeps a corrupt stream from allocating unbounded memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_RANGES = 4096;
/// ```
const MAX_RANGES: u32 = 4096;

/// What:
///     The bytes a path may have in a request.
/// `u32` is a 32-bit unsigned whole number,
///     the sibling of `usize` and `u64`;
///     Linux paths are at most 4096 bytes (`PATH_MAX`),
///     so a million leaves room for any path.
/// Why:
///     Capping the length keeps a corrupt stream from allocating unbounded memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_PATH_BYTES = 1048576;
/// ```
const MAX_PATH_BYTES: u32 = 1_048_576;

/// What:
///     One part of one file that the server asks the helper to hold in memory.
///     `device` and `inode` name the file the server mapped;
///     `path` is where the helper can open it;
///     `offset` and `length` are bytes within the file.
/// Why:
///     The helper locks a range only when the file at `path` has the same device and inode,
///     so a library replaced on disk is left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileRangeToHold = { device: number; inode: number; offset: number; length: number; path: number[] };
/// ```
#[derive(Clone, Debug)]
pub struct FileRangeToHold {
    /// The device number of the file the server mapped.
    pub device: u64,
    /// The inode number of the file the server mapped.
    pub inode: u64,
    /// The first byte of the range within the file.
    pub offset: u64,
    /// The number of bytes of the range.
    pub length: u64,
    /// The path the helper opens,
    /// as the operating system's bytes.
    pub path: Vec<u8>,
}

/// What:
///     How much of one requested range a helper holds.
///     `HeldAll` is the whole range;
///     `HeldLessLockRefused` is less because the lock limit or the kernel refused;
///     `NotHeldFileChanged` is nothing or less because the file and mapping do not match.
/// Why:
///     The server tells a file changed from a lock refusal,
///     naming the file in its log only for the former.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HoldingOutcome = 'held-all' | 'held-less-lock-refused' | 'not-held-file-changed';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoldingOutcome {
    /// Every byte of the range was locked.
    HeldAll,
    /// Fewer bytes than asked were locked because the lock limit or the kernel refused.
    HeldLessLockRefused,
    /// Nothing or fewer bytes were locked because the path is missing or names another file.
    NotHeldFileChanged,
}

/// What:
///     The helper's answer for one requested range.
///     `held_bytes` counts the locked bytes from the range's offset;
///     `outcome` says why fewer were held;
///     `reason` is the words for the log.
/// Why:
///     The server records what was held and writes the reason once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileRangeAnswer = { heldBytes: number; outcome: HoldingOutcome; reason: string };
/// ```
#[derive(Clone, Debug)]
pub struct FileRangeAnswer {
    /// The number of locked bytes from the range's offset.
    pub held_bytes: u64,
    /// Whether all,
    /// fewer or none were held.
    pub outcome: HoldingOutcome,
    /// Why fewer than the whole range were held;
    /// empty when all were held.
    pub reason: String,
}

/// What:
///     Turns a holding outcome into the byte written on the pipe.
/// `&HoldingOutcome` lends the outcome to be read.
/// Why:
///     The wire format has one fixed number for each case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outcomeCode(outcome: HoldingOutcome): number;
/// ```
fn outcome_code(outcome: HoldingOutcome) -> u8 {
    // `match` picks the branch for the value; each arm is a fixed primitive number.
    return match outcome {
        HoldingOutcome::HeldAll => 0_u8,
        HoldingOutcome::HeldLessLockRefused => 1_u8,
        HoldingOutcome::NotHeldFileChanged => 2_u8,
    };
}

/// What:
///     Reads a holding outcome from its byte.
///     `code` is the number the helper wrote.
/// Why:
///     The server turns the code back into the enum the rest of the program matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outcomeFromCode(code: number): HoldingOutcome;
/// ```
fn outcome_from_code(code: u8) -> io::Result<HoldingOutcome> {
    // What:     `match` on the number; `_` is any other value and builds an error.
    // Why:      A corrupt byte is a failure of the conversation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (code) { case 0: return 'held-all'; case 1: return 'held-less-lock-refused'; case 2: return 'not-held-file-changed'; default: throw new Error('bad outcome'); }
    // ```
    return match code {
        0_u8 => Ok(HoldingOutcome::HeldAll),
        1_u8 => Ok(HoldingOutcome::HeldLessLockRefused),
        2_u8 => Ok(HoldingOutcome::NotHeldFileChanged),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the helper answered an unknown outcome",
        )),
    };
}

/// What:
///     Writes one unsigned 64-bit number in little-endian byte order.
///     `writer` is where the bytes go and `value` is the number.
/// Why:
///     Both programs read the number back with the byte order fixed,
///     whatever the processor uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeU64(writer: Writable, value: number): void { writer.write(Buffer.from(new BigUint64Array([BigInt(value)]).buffer)); }
/// ```
fn write_u64(
    writer: &mut impl io::Write,
    value: u64,
) -> io::Result<()> {
    // What:     `.to_le_bytes()` turns the number into eight bytes in little-endian order;
    //           `.write_all(...)` writes every one of them, and `?` returns a failure at once.
    // Why:      A request and an answer carry offsets, lengths and inodes as `u64`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writer.write(Buffer.from(new BigUint64Array([BigInt(value)]).buffer));
    // ```
    writer.write_all(&value.to_le_bytes())?;
    return Ok(());
}

/// What:
///     Writes one unsigned 32-bit number in little-endian byte order.
///     `writer` is where the bytes go and `value` is the number.
/// Why:
///     Counts and path lengths are 32-bit numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeU32(writer: Writable, value: number): void;
/// ```
fn write_u32(
    writer: &mut impl io::Write,
    value: u32,
) -> io::Result<()> {
    // `to_le_bytes` and `write_all` are the same as for `u64` with four bytes.
    writer.write_all(&value.to_le_bytes())?;
    return Ok(());
}

/// What:
///     Reads exactly `bytes` bytes into a buffer.
///     `reader` is where the bytes come from and `buffer` is filled to its length.
/// Why:
///     A pipe may hand back fewer bytes than asked for in one read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read_exactly(reader: Readable, buffer: Buffer): void;
/// ```
fn read_exactly(
    reader: &mut impl io::Read,
    buffer: &mut [u8],
) -> io::Result<()> {
    // What:     `reader.read_exact(buffer)` keeps reading until the buffer is full or the pipe ends.
    //           `?` returns a failure such as an unexpected end.
    // Why:      A short read would misread the next number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // `readExactly` keeps reading until `buffer.length` bytes arrived.
    // ```
    reader.read_exact(buffer)?;
    return Ok(());
}

/// What:
///     Reads one unsigned 64-bit little-endian number.
///     `reader` is where the bytes come from.
/// Why:
///     Both programs read back what the other wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readU64(reader: Readable): number;
/// ```
fn read_u64(reader: &mut impl io::Read) -> io::Result<u64> {
    // What:     `let mut bytes = [0_u8; 8];` makes the buffer; `read_exactly` fills it;
    //           `u64::from_le_bytes(bytes)` turns it back into the number.
    // Why:      The byte order is fixed on both sides.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = Buffer.alloc(8); read_exactly(reader, bytes); return Number(bytes.readBigUInt64LE());
    // ```
    let mut bytes = [0_u8; 8];
    read_exactly(reader, &mut bytes)?;
    return Ok(u64::from_le_bytes(bytes));
}

/// What:
///     Reads one unsigned 32-bit little-endian number.
///     `reader` is where the bytes come from.
/// Why:
///     Counts and path lengths are 32-bit numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readU32(reader: Readable): number;
/// ```
fn read_u32(reader: &mut impl io::Read) -> io::Result<u32> {
    // `let mut bytes = [0_u8; 4];` is the buffer; `read_exactly` fills it; `from_le_bytes` converts it.
    let mut bytes = [0_u8; 4];
    read_exactly(reader, &mut bytes)?;
    return Ok(u32::from_le_bytes(bytes));
}

/// What:
///     Writes one request:
///     its count of ranges,
///     then each range's numbers and path bytes.
///     `writer` is where the bytes go and `ranges` are the ranges to ask for.
/// Why:
///     A helper sleeps in a read on its pipe until one request arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRequest(writer: Writable, ranges: FileRangeToHold[]): void;
/// ```
pub fn write_request(
    writer: &mut impl io::Write,
    ranges: &[FileRangeToHold],
) -> io::Result<()> {
    // What:     `u32::try_from(ranges.len())` converts the count to the wire width, or fails;
    //           `.map_err(|_| ...)` turns the failure into an input error; `?` returns it at once.
    // Why:      A list wider than 32 bits cannot be written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ranges.length > 0xffffffff) throw new Error('too many ranges');
    // ```
    let count = u32::try_from(ranges.len()).map_err(|_| {
        return io::Error::new(
            io::ErrorKind::InvalidInput,
            "the request has more ranges than the format holds",
        );
    })?;
    // Writes the range count.
    write_u32(writer, count)?;
    // What:     `for range in ranges` visits each range in order.
    // Why:      The helper answers in the same order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const range of ranges) { ... }
    // ```
    for range in ranges {
        // What:     `u32::try_from(range.path.len())` converts the path's byte length, or fails.
        // Why:      The path length must fit the format.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (range.path.length > 0xffffffff) throw new Error('path too long');
        // ```
        let path_length = u32::try_from(range.path.len()).map_err(|_| {
            return io::Error::new(
                io::ErrorKind::InvalidInput,
                "a path in the request is longer than the format holds",
            );
        })?;
        write_u64(writer, range.device)?;
        write_u64(writer, range.inode)?;
        write_u64(writer, range.offset)?;
        write_u64(writer, range.length)?;
        write_u32(writer, path_length)?;
        // What:     `writer.write_all(&range.path)` writes the path's bytes; `&` lends them.
        // Why:      The helper opens the file by these bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writer.write(range.path);
        // ```
        writer.write_all(&range.path)?;
    }
    // What:     `Ok(())` is success, the tail expression of this function.
    // Why:      The caller then flushes the pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///     Reads one request,
///     or answers nothing when the other end closed the pipe before a request began.
///     `reader` is where the bytes come from.
/// Why:
///     A helper ends when the server ends,
///     which closes the pipe's writing end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRequest(reader: Readable): FileRangeToHold[] | undefined;
/// ```
pub fn read_request(reader: &mut impl io::Read) -> io::Result<Option<Vec<FileRangeToHold>>> {
    // What:     `let mut first = [0_u8; 4];` is the room for the count;
    //           `let mut filled = 0_usize;` counts bytes read so far.
    // Why:      A closed pipe answers zero bytes at the first read, which is the end;
    //           a pipe that closes halfway through the count is a truncated request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = Buffer.alloc(4); let filled = 0;
    // ```
    let mut first = [0_u8; 4];
    let mut filled = 0_usize;
    // What:     `while filled < first.len()` reads until the count's four bytes arrived.
    // Why:      One read may return fewer bytes than asked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (filled < 4) { const n = reader.read(first.subarray(filled)); if (n === 0) { ... } filled += n; }
    // ```
    while filled < first.len() {
        // What:     `reader.read(&mut first[filled..])` reads into the rest of the buffer;
        //           `&mut first[filled..]` lends the unread slice; `?` returns a failure at once.
        // Why:      The kernel writes as many bytes as are ready.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const n = reader.read(first.subarray(filled));
        // ```
        let read = reader.read(&mut first[filled..])?;
        // What:     `if read == 0` runs when the pipe closed; `if filled == 0` means no request began.
        // Why:      A clean end is the server ending; a partial count is a broken request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (read === 0) { if (filled === 0) return undefined; throw new Error('truncated count'); }
        // ```
        if read == 0 {
            if filled == 0 {
                return Ok(None);
            }
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the pipe closed inside a request's range count",
            ));
        }
        filled += read;
    }
    // What:     `u32::from_le_bytes(first)` turns the four bytes into the count.
    // Why:      The count says how many ranges follow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = first.readUInt32LE(0);
    // ```
    let count = u32::from_le_bytes(first);
    // What:     `if count > MAX_RANGES` refuses an unreasonable count.
    // Why:      A corrupt stream must not make the helper allocate unbounded memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (count > MAX_RANGES) throw new Error('too many ranges');
    // ```
    if count > MAX_RANGES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the request has more ranges than a helper accepts",
        ));
    }
    // What:     `Vec::with_capacity(count as usize)` reserves the list for the coming ranges.
    // Why:      The count is known before reading the ranges.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ranges = [];
    // ```
    let mut ranges = Vec::with_capacity(count as usize);
    // `for _ in 0..count` repeats once for each range.
    for _ in 0..count {
        // Reads one range's four numbers and its path length.
        let device = read_u64(reader)?;
        let inode = read_u64(reader)?;
        let offset = read_u64(reader)?;
        let length = read_u64(reader)?;
        let path_length = read_u32(reader)?;
        // What:     `if path_length > MAX_PATH_BYTES` refuses an unreasonable path length.
        // Why:      A corrupt stream must not make the helper allocate unbounded memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (path_length > MAX_PATH_BYTES) throw new Error('path too long');
        // ```
        if path_length > MAX_PATH_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "a path in the request is longer than a helper accepts",
            ));
        }
        // What:     `vec![0_u8; path_length as usize]` makes a buffer of that many zero bytes;
        //           `read_exactly(reader, &mut path)` fills it; `&mut path` lends it to be written.
        // Why:      The path's bytes come after its length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = Buffer.alloc(path_length); read_exactly(reader, path);
        // ```
        let mut path = vec![0_u8; path_length as usize];
        read_exactly(reader, &mut path)?;
        // `ranges.push(FileRangeToHold { ... })` appends the range; each field is short for `field: field`.
        ranges.push(FileRangeToHold {
            device,
            inode,
            offset,
            length,
            path,
        });
    }
    // What:     `Ok(Some(ranges))` is a complete request; no trailing `;` makes it the answer.
    // Why:      The helper then holds the ranges.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ranges;
    // ```
    return Ok(Some(ranges));
}

/// What:
///     Writes one request's answers:
///     the count,
///     then each answer's bytes held,
///     outcome and reason.
///     `writer` is where the bytes go and `answers` are the answers.
/// Why:
///     The server reads how much was held and why less was held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAnswers(writer: Writable, answers: FileRangeAnswer[]): void;
/// ```
pub fn write_answers(
    writer: &mut impl io::Write,
    answers: &[FileRangeAnswer],
) -> io::Result<()> {
    // Converts the count to the wire width, or fails.
    let count = u32::try_from(answers.len()).map_err(|_| {
        return io::Error::new(
            io::ErrorKind::InvalidInput,
            "the answers are more than the format holds",
        );
    })?;
    write_u32(writer, count)?;
    // `for answer in answers` visits each answer in the request's order.
    for answer in answers {
        // Writes the held byte count and the outcome's code.
        write_u64(writer, answer.held_bytes)?;
        // `outcome_code(answer.outcome)` turns the enum into its fixed byte.
        writer.write_all(&[outcome_code(answer.outcome)])?;
        // What:     `answer.reason.as_bytes()` views the reason as bytes; `&` lends them.
        // Why:      A reason is text; its length is written first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reason = Buffer.from(answer.reason, 'utf8');
        // ```
        let reason = answer.reason.as_bytes();
        // Converts the reason's byte length to the wire width, or fails.
        let reason_length = u32::try_from(reason.len()).map_err(|_| {
            return io::Error::new(
                io::ErrorKind::InvalidInput,
                "a reason in the answer is longer than the format holds",
            );
        })?;
        write_u32(writer, reason_length)?;
        // `writer.write_all(reason)` writes the reason's bytes.
        writer.write_all(reason)?;
    }
    return Ok(());
}

/// What:
///     Reads one request's answers.
///     `reader` is where the bytes come from.
/// Why:
///     The server records what the helper held for each requested range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAnswers(reader: Readable): FileRangeAnswer[];
/// ```
pub fn read_answers(reader: &mut impl io::Read) -> io::Result<Vec<FileRangeAnswer>> {
    // Reads the answer count and refuses an unreasonable one.
    let count = read_u32(reader)?;
    if count > MAX_RANGES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the helper answered more ranges than the format accepts",
        ));
    }
    // `Vec::with_capacity(count as usize)` reserves the list for the coming answers.
    let mut answers = Vec::with_capacity(count as usize);
    // `for _ in 0..count` repeats once for each answer.
    for _ in 0..count {
        // Reads the held byte count and the outcome's byte.
        let held_bytes = read_u64(reader)?;
        // What:     `let mut code = [0_u8; 1]; read_exactly(reader, &mut code)?;` reads one byte.
        // Why:      The outcome is one byte between the count and the reason's length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const code = Buffer.alloc(1); read_exactly(reader, code);
        // ```
        let mut code = [0_u8; 1];
        read_exactly(reader, &mut code)?;
        // `outcome_from_code(code[0])?` turns the byte back into the enum.
        let outcome = outcome_from_code(code[0])?;
        // Reads the reason's path length and refuses an unreasonable one.
        let reason_length = read_u32(reader)?;
        if reason_length > MAX_PATH_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "a reason in the answer is longer than the format accepts",
            ));
        }
        // `vec![0_u8; reason_length as usize]` makes the buffer; `read_exactly` fills it.
        let mut reason_bytes = vec![0_u8; reason_length as usize];
        read_exactly(reader, &mut reason_bytes)?;
        // What:     `String::from_utf8_lossy(&reason_bytes)` reads the bytes as UTF-8 with a replacement
        //           character where they are not; `.into_owned()` copies the borrowed text into owned text.
        //           `&reason_bytes` lends the bytes.
        // Why:      The server logs the reason as text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reason = new TextDecoder().decode(reason_bytes);
        // ```
        let reason = String::from_utf8_lossy(&reason_bytes).into_owned();
        // `answers.push(FileRangeAnswer { ... })` appends the answer.
        answers.push(FileRangeAnswer {
            held_bytes,
            outcome,
            reason,
        });
    }
    // `Ok(answers)` is the tail expression; it carries the list to the server.
    return Ok(answers);
}

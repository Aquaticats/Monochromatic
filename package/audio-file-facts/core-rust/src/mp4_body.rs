//! An MP4 box can be a borrowed part of a small movie or a file range.
//! Use the same ISO size checks as playback.
//! Large files never require loading
//! sample tables or cover artwork simply to find a sibling text tag.

use super::invalid;
use monochromatic_audio_decode::mp4::{
    boxes,
    header,
};
use std::{
    borrow::Cow,
    io::{
        self,
        Read,
        Seek,
        SeekFrom,
    },
    ops::Range,
};

#[derive(Clone)]
pub(super) enum Body<'a> {
    File(Range<u64>),
    Memory(&'a [u8]),
}

/// What:
/// Use file offsets relative to ftyp,
/// even after an external tag.
/// Why:
/// APE and ID3 prepended to a complete recording move the media bytes
/// and every box together.
/// QuickTime chapter and audio chunk offsets still
/// refer to the original file,
/// as they do in playback.
/// In TypeScript,
/// `return readAt(originalFile, headerStart + offset)`.
pub(super) struct Relative<'a, R> {
    pub(super) source: &'a mut R,
    pub(super) origin: u64,
}

impl<R: Read> Read for Relative<'_, R> {
    fn read(
        &mut self,
        bytes: &mut [u8],
    ) -> io::Result<usize> {
        return self.source.read(bytes);
    }
}

impl<R: Seek> Seek for Relative<'_, R> {
    fn seek(
        &mut self,
        to: SeekFrom,
    ) -> io::Result<u64> {
        let physical = match to {
            SeekFrom::Start(offset) => SeekFrom::Start(
                self.origin
                    .checked_add(offset)
                    .ok_or_else(|| return invalid("MP4 offset overflow"))?,
            ),
            _ => to,
        };
        return self
            .source
            .seek(physical)?
            .checked_sub(self.origin)
            .ok_or_else(|| return invalid("position before the MP4 file"));
    }
}

impl<'a> Body<'a> {
    /// What:
    /// Visit one child and advance by its complete declared length.
    /// Why:
    /// The root and nested media data may be much larger than memory.
    /// In TypeScript,
    /// `return {type, range: [headerEnd, boxEnd]}`.
    pub(super) fn next<R: Read + Seek>(
        &mut self,
        source: &mut R,
    ) -> io::Result<Option<([u8; 4], Self)>> {
        match self {
            Self::Memory(bytes) => {
                return Ok(
                    boxes::next(bytes)?.map(|(kind, data)| return (kind, Self::Memory(data)))
                );
            }
            Self::File(range) => {
                let Some(item) = header(source, range.start, range.end)? else {
                    return Ok(None);
                };
                range.start = item.body.end;
                return Ok(Some((item.kind, Self::File(item.body))));
            }
        }
    }

    pub(super) fn child<R: Read + Seek>(
        &self,
        source: &mut R,
        tag: &[u8; 4],
    ) -> io::Result<Option<Self>> {
        let mut fields = self.clone();
        while let Some((kind, part)) = fields.next(source)? {
            if &kind == tag {
                return Ok(Some(part));
            }
        }
        return Ok(None);
    }

    pub(super) fn len(&self) -> u64 {
        return match self {
            Self::Memory(bytes) => bytes.len() as u64,
            Self::File(range) => range.end - range.start,
        };
    }

    /// A FullBox stores a version and flags before its actual children.
    pub(super) fn skip(
        &mut self,
        count: usize,
    ) -> io::Result<()> {
        if self.len() < count as u64 {
            return Err(invalid("short MP4 metadata header"));
        }
        match self {
            Self::File(range) => range.start += count as u64,
            Self::Memory(data) => *data = &data[count..],
        }
        return Ok(());
    }

    /// The caller chooses the relevant tag or visual limit.
    pub(super) fn data<R: Read + Seek>(
        &self,
        source: &mut R,
        limit: usize,
    ) -> io::Result<Cow<'a, [u8]>> {
        if self.len() > limit as u64 {
            return Err(invalid("oversized MP4 metadata field"));
        }
        match self {
            Self::Memory(bytes) => return Ok(Cow::Borrowed(bytes)),
            Self::File(range) => {
                let mut bytes = Vec::new();
                bytes
                    .try_reserve_exact(self.len() as usize)
                    .map_err(io::Error::other)?;
                bytes.resize(self.len() as usize, 0);
                source.seek(SeekFrom::Start(range.start))?;
                source.read_exact(&mut bytes)?;
                return Ok(Cow::Owned(bytes));
            }
        }
    }
}

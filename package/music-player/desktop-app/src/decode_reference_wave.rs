//! Independent test reader for the floating-point WAVE pipe produced by FFmpeg.
//! This file is compiled only by the desktop integration tests.
//! The process writes an unknown-length data chunk and signals EOF by closing stdout.

use super::AudioSpec;
use std::io::{
    self,
    ErrorKind,
    Read,
};
use std::process::ChildStdout;

pub(super) struct Pipe {
    data: ChildStdout,
    spec: AudioSpec,
    storage: Vec<u8>,
}

/// Never allocate from a length read from a pipe header.
fn discard(
    input: &mut impl Read,
    bytes: u64,
) -> io::Result<()> {
    if io::copy(&mut input.take(bytes), &mut io::sink())? != bytes {
        return Err(io::Error::new(
            ErrorKind::UnexpectedEof,
            "short reference WAVE chunk",
        ));
    }
    return Ok(());
}

fn layout(
    input: &mut impl Read,
    size: u32,
) -> io::Result<AudioSpec> {
    let mut bytes = [0; 16];
    if size < bytes.len() as u32 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "missing reference WAVE layout",
        ));
    }
    input.read_exact(&mut bytes)?;
    let tag = u16::from_le_bytes([bytes[0], bytes[1]]);
    let channels = u16::from_le_bytes([bytes[2], bytes[3]]);
    let rate = u32::from_le_bytes(bytes[4..8].try_into().expect("sample rate"));
    let depth = u16::from_le_bytes([bytes[14], bytes[15]]);
    let mut rest = u64::from(size) - bytes.len() as u64;
    // WAVE_FORMAT_EXTENSIBLE stores the underlying format in a GUID.
    let sample_tag = if tag == 0xfffe && rest >= 24 {
        let mut extended = [0; 24];
        input.read_exact(&mut extended)?;
        rest -= extended.len() as u64;
        u16::from_le_bytes([extended[8], extended[9]])
    } else {
        tag
    };
    if sample_tag != 3
        || depth != u8::BITS as u16 * size_of::<f32>() as u16
        || channels == 0
        || rate == 0
    {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "expected FFmpeg floating-point PCM",
        ));
    }
    discard(input, rest + u64::from(size & 1))?;
    return Ok(AudioSpec {
        rate,
        channels,
        duration_secs: 0.0,
    });
}

impl Pipe {
    /// Read the format chunk before accepting any audio.
    pub(super) fn open(mut data: ChildStdout) -> io::Result<Self> {
        let mut riff = [0; 12];
        data.read_exact(&mut riff)?;
        if &riff[..4] != b"RIFF" || &riff[8..] != b"WAVE" {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "reference output is not RIFF WAVE",
            ));
        }
        let mut found = None;
        loop {
            let mut header = [0; 8];
            data.read_exact(&mut header)?;
            let size = u32::from_le_bytes(header[4..].try_into().expect("chunk size"));
            match &header[..4] {
                b"fmt " => found = Some(layout(&mut data, size)?),
                b"data" => {
                    let spec = found.ok_or_else(|| {
                        return io::Error::new(ErrorKind::InvalidData, "no reference WAVE format");
                    })?;
                    // Match the PCM reader's power-of-two block near a tenth of a second.
                    let frames = 1_usize << (spec.rate / 10).max(1).ilog2();
                    let bytes = frames * usize::from(spec.channels) * size_of::<f32>();
                    return Ok(Self {
                        data,
                        spec,
                        storage: vec![0; bytes],
                    });
                }
                _ => discard(&mut data, u64::from(size) + u64::from(size & 1))?,
            }
        }
    }

    pub(super) fn spec(&self) -> AudioSpec {
        return self.spec;
    }

    /// Gather a complete block or the remaining whole frames at the pipe boundary.
    pub(super) fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        let mut count = 0;
        while count < self.storage.len() {
            match self.data.read(&mut self.storage[count..]) {
                Ok(0) => break,
                Ok(size) => count += size,
                Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
        if !count.is_multiple_of(usize::from(self.spec.channels) * size_of::<f32>()) {
            return Err(io::Error::new(
                ErrorKind::UnexpectedEof,
                "partial reference PCM frame",
            ));
        }
        return Ok(self.storage[..count]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&word| return f32::from_le_bytes(word))
            .collect());
    }
}

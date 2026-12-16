//! Tests for the decode loop's handling of persistent source I/O errors.

use super::*;
use std::io::Cursor;
use symphonia::core::audio::{
    AudioBuffer,
    AudioSpec as SymphoniaAudioSpec,
    Channels,
    GenericAudioBufferRef,
};
use symphonia::core::codecs::{
    CodecInfo,
    audio::{
        AudioCodecParameters,
        AudioDecoder,
        FinalizeResult,
        well_known::CODEC_ID_PCM_S16LE,
    },
};
use symphonia::core::errors::Error;
use symphonia::core::formats::{
    FORMAT_ID_NULL,
    FormatInfo,
    FormatReader,
    MediaInfo,
    SeekMode,
    SeekTo,
    SeekedTo,
    Track,
};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::{
    Metadata,
    MetadataLog,
};
use symphonia::core::packet::{
    Packet,
    PacketRef,
};
use symphonia::core::units::{
    Duration,
    Timestamp,
};

// A format reader whose first two next_packet calls fail with a source I/O error,
// then end cleanly so the broken loop cannot spin forever.
struct FailingFormat {
    format_info: FormatInfo,
    media_info: MediaInfo,
    tracks: Vec<Track>,
    metadata_log: MetadataLog,
    calls: usize,
}

// The FormatReader implementation that feeds a persistent I/O error.
impl FormatReader for FailingFormat {
    // Returns the fixed container description.
    fn format_info(&self) -> &FormatInfo {
        return &self.format_info;
    }

    // Returns the fixed media description.
    fn media_info(&self) -> &MediaInfo {
        return &self.media_info;
    }

    // Returns the empty metadata log.
    fn metadata(&mut self) -> Metadata<'_> {
        return self.metadata_log.metadata();
    }

    // Refuses seeks; this test only pulls packets.
    fn seek(
        &mut self,
        _mode: SeekMode,
        _to: SeekTo,
    ) -> Result<SeekedTo, Error> {
        return Err(Error::Unsupported("not seeked"));
    }

    // Returns no tracks; the loop matches the packet track id directly.
    fn tracks(&self) -> &[Track] {
        return &self.tracks;
    }

    // Yields packets for the decoder on the first calls, then a clean end.
    fn next_packet(&mut self) -> Result<Option<Packet>, Error> {
        self.calls += 1;
        if self.calls <= 2 {
            return Ok(Some(Packet::new(
                1,
                Timestamp::new(0),
                Duration::new(0),
                Vec::<u8>::new(),
            )));
        }
        return Ok(None);
    }

    // Returns an empty media stream; unused by this test.
    fn into_inner<'s>(self: Box<Self>) -> MediaSourceStream<'s>
    where
        Self: 's,
    {
        return MediaSourceStream::new(
            Box::new(Cursor::new(Vec::<u8>::new())),
            Default::default(),
        );
    }
}

// A decoder that keeps empty buffers; the failing format never yields a packet.
struct EmptyDecoder {
    codec_info: CodecInfo,
    codec_params: AudioCodecParameters,
    buffer: AudioBuffer<f32>,
}

// The AudioDecoder implementation that reports an empty decoded buffer.
impl AudioDecoder for EmptyDecoder {
    // Resets nothing because there is no decoder state.
    fn reset(&mut self) {}

    // Returns the fixed codec description.
    fn codec_info(&self) -> &CodecInfo {
        return &self.codec_info;
    }

    // Returns the fixed codec parameters.
    fn codec_params(&self) -> &AudioCodecParameters {
        return &self.codec_params;
    }

    // Reports a persistent source I/O error on every packet.
    fn decode_ref(
        &mut self,
        _packet: &PacketRef<'_>,
    ) -> Result<GenericAudioBufferRef<'_>, Error> {
        return Err(Error::IoError(std::io::Error::other("descriptor revoked")));
    }

    // Reports no verification result.
    fn finalize(&mut self) -> FinalizeResult {
        return FinalizeResult {
            verify_ok: None,
        };
    }

    // Returns the empty buffer.
    fn last_decoded(&self) -> GenericAudioBufferRef<'_> {
        return GenericAudioBufferRef::F32(&self.buffer);
    }
}

// A persistent I/O error from the decoder ends the decode loop as a PlayerError::Io.
#[test]
fn a_persistent_io_error_is_returned_instead_of_skipped() {
    let mut codec_params = AudioCodecParameters::new();
    codec_params.for_codec(CODEC_ID_PCM_S16LE);
    codec_params.with_sample_rate(44100);
    codec_params.with_channels(Channels::Discrete(1));
    let codec_info = CodecInfo {
        short_name: "test",
        long_name: "test",
        profiles: &[],
    };
    let buffer = AudioBuffer::new(
        SymphoniaAudioSpec::new(44100, Channels::Discrete(1)),
        0,
    );
    let format = FailingFormat {
        format_info: FormatInfo {
            format: FORMAT_ID_NULL,
            short_name: "test",
            long_name: "test",
        },
        media_info: MediaInfo::default(),
        tracks: Vec::new(),
        metadata_log: MetadataLog::default(),
        calls: 0,
    };
    let mut source = SymphoniaSource {
        format: Box::new(format),
        decoder: Box::new(EmptyDecoder {
            codec_info,
            codec_params,
            buffer,
        }),
        track_id: 1,
        spec: AudioSpec {
            rate: 44100,
            channels: 1,
            duration_secs: 0.0,
        },
        pending: None,
        n_frames: None,
    };

    let error = source
        .decode_next_raw()
        .expect_err("a persistent I/O error must be returned");

    assert!(matches!(
        error,
        PlayerError::Decode(Error::IoError(_))
    ));
}

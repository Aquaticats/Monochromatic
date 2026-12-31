//! Compare exact first PCM,
//! sustained playback and seeks using the previous player.
//! The fixtures exercise AIFF,
//! AIFF-C and the G.711 codecs shared with WAVE.

/// Reuse the same timing arms,
/// sample checks and seek calls as WAVE ADPCM.
#[path = "aiff_stream_speed.rs"]
mod stream;

/// Each phase has its own sample and timing requirement.
fn check(
    name: &str,
    bytes: &[u8],
    failures: &mut Vec<String>,
) {
    crate::mp3_speed_tests::check(name, bytes, failures);
    stream::check(name, bytes, failures);
}

/// Match Symphonia's MAX_FRAMES_PER_PACKET from symphonia-format-riff/src/common.rs.
/// Use enough complete stereo packets for both a long decode and a midpoint seek
/// on a common packet boundary.
/// Most of a second at the fixture's 48 kHz rate.
const PACKET: u32 = 1152;
const FRAMES: u32 = PACKET * 32;
const CHANNELS: u16 = 2;
const RATE: u32 = 48_000;

/// Reproducible integer input.
/// The high byte changes between successive packets.
/// Over the recording every possible G.711 codeword occurs.
fn values() -> impl Iterator<Item = i16> {
    return (0..FRAMES * u32::from(CHANNELS)).map(|sample| return sample as i16);
}

/// The extended frequency,
/// version and empty Pascal string match FFmpeg n9.1's AIFF muxer.
fn aiff(
    tag: Option<&[u8; 4]>,
    bits: u16,
    payload: &[u8],
) -> Vec<u8> {
    let mut fields = CHANNELS.to_be_bytes().to_vec();
    fields.extend_from_slice(&FRAMES.to_be_bytes());
    fields.extend_from_slice(&bits.to_be_bytes());
    let mut extended = [0; 10];
    extended[..2].copy_from_slice(&(0x3fff + RATE.ilog2() as u16).to_be_bytes());
    let mantissa = u64::from(RATE) << (u64::BITS - 1 - RATE.ilog2());
    extended[2..].copy_from_slice(&mantissa.to_be_bytes());
    fields.extend_from_slice(&extended);
    let mut body = if let Some(codec) = tag {
        fields.extend_from_slice(codec);
        fields.extend_from_slice(&[0, 0]);
        let mut compressed = b"AIFCFVER".to_vec();
        compressed.extend_from_slice(&4_u32.to_be_bytes());
        compressed.extend_from_slice(&0xa280_5140_u32.to_be_bytes());
        compressed
    } else {
        b"AIFF".to_vec()
    };
    body.extend_from_slice(b"COMM");
    body.extend_from_slice(&(fields.len() as u32).to_be_bytes());
    body.extend(fields);
    body.extend_from_slice(b"SSND");
    let alignment = [0; 2 * size_of::<u32>()];
    body.extend_from_slice(&((alignment.len() + payload.len()) as u32).to_be_bytes());
    body.extend_from_slice(&alignment);
    body.extend_from_slice(payload);
    let mut file = b"FORM".to_vec();
    file.extend_from_slice(&(body.len() as u32).to_be_bytes());
    file.extend(body);
    return file;
}

/// WAVEFORMATEX places one A-law or mu-law byte in each channel's slot.
fn wave(
    tag: u16,
    codes: &[u8],
) -> Vec<u8> {
    let mut format = tag.to_le_bytes().to_vec();
    format.extend_from_slice(&CHANNELS.to_le_bytes());
    format.extend_from_slice(&RATE.to_le_bytes());
    format.extend_from_slice(&(RATE * u32::from(CHANNELS)).to_le_bytes());
    format.extend_from_slice(&CHANNELS.to_le_bytes());
    format.extend_from_slice(&(u8::BITS as u16).to_le_bytes());
    format.extend_from_slice(&0_u16.to_le_bytes());
    let mut body = b"WAVEfmt ".to_vec();
    body.extend_from_slice(&(format.len() as u32).to_le_bytes());
    body.extend(format);
    body.extend_from_slice(b"data");
    body.extend_from_slice(&(codes.len() as u32).to_le_bytes());
    body.extend_from_slice(codes);
    let mut file = b"RIFF".to_vec();
    file.extend_from_slice(&(body.len() as u32).to_le_bytes());
    file.extend(body);
    return file;
}

#[test]
fn aiff_and_g711_start_playback_and_seek_meet_the_previous_cost() {
    let mut failures = Vec::new();
    let big: Vec<u8> = values().flat_map(i16::to_be_bytes).collect();
    let little: Vec<u8> = values().flat_map(i16::to_le_bytes).collect();
    let packed: Vec<u8> = values()
        .flat_map(|sample| {
            let [high, low] = sample.to_be_bytes();
            return [high, low, high ^ low];
        })
        .collect();
    let float: Vec<u8> = values()
        .flat_map(|sample| {
            return (f32::from(sample) / -f32::from(i16::MIN)).to_be_bytes();
        })
        .collect();
    let codes: Vec<u8> = values()
        .map(|sample| return sample.to_be_bytes()[0])
        .collect();
    check("signed16.aiff", &aiff(None, 16, &big), &mut failures);
    check("signed24.aiff", &aiff(None, 24, &packed), &mut failures);
    check(
        "sowt.aifc",
        &aiff(Some(b"sowt"), 16, &little),
        &mut failures,
    );
    check(
        "float.aifc",
        &aiff(Some(b"fl32"), 32, &float),
        &mut failures,
    );
    // WAVE_FORMAT_ALAW and WAVE_FORMAT_MULAW from the RIFF audio tag table.
    for (tag, codec, name) in [(6, b"alaw", "alaw"), (7, b"ulaw", "mulaw")] {
        check(
            &format!("{name}.aifc"),
            &aiff(Some(codec), 8, &codes),
            &mut failures,
        );
        check(&format!("{name}.wav"), &wave(tag, &codes), &mut failures);
    }
    assert!(
        failures.is_empty(),
        "AIFF and G.711 speed checks failed {failures:?}"
    );
}

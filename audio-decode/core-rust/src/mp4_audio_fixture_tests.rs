//! Repackage the player's short recording with the ISO and QuickTime
//! sound descriptions produced by FFmpeg n9.1.
//! The reference and candidate
//! read identical bytes.
//! No encoder or subprocess runs during a test.

pub(super) const WAVE: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.wav");
const TEMPLATE: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.alac.m4a");
const AAC: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.aac.m4a");
const FLAC: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.flac");
const MP3: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.mp3");

/// The older player accepts both forms of MPEG audio and the version-one
/// QuickTime AAC and PCM entries.
/// Float PCM's byte order needs its own check.
pub(super) struct Case {
    pub(super) name: &'static str,
    pub(super) bytes: Vec<u8>,
    pub(super) source: &'static [u8],
}

const WORD: usize = size_of::<u32>();
const HEADER: usize = WORD * 2;

fn atom(
    tag: &[u8; 4],
    body: &[u8],
) -> Vec<u8> {
    let size = (HEADER + body.len()) as u32;
    return [&size.to_be_bytes()[..], tag, body].concat();
}

pub(super) fn words(
    tag: &[u8; 4],
    numbers: &[u32],
) -> Vec<u8> {
    let body = numbers
        .iter()
        .flat_map(|n| return n.to_be_bytes())
        .collect::<Vec<_>>();
    return atom(tag, &body);
}

/// Each fixture is known to have a single instance of the requested box.
fn find<'a>(
    bytes: &'a [u8],
    kind: &[u8; 4],
) -> &'a [u8] {
    let start = bytes
        .windows(kind.len())
        .position(|part| return part == kind)
        .expect("fixture field")
        - WORD;
    let size = u32::from_be_bytes(*bytes[start..].first_chunk().expect("box size"));
    return &bytes[start..start + size as usize];
}

/// The archived tracks share a movie clock,
/// channel count and sample rate.
/// Rebuild the sample table and its one chunk after replacing the packet bytes.
pub(super) fn movie(
    entry: Vec<u8>,
    times: Vec<u8>,
    sizes: Vec<u8>,
    media: &[u8],
    delay: u32,
) -> Vec<u8> {
    let part = |tag: &[u8; 4]| return find(TEMPLATE, tag);
    let mut track_header = part(b"mdhd").to_vec();
    let mut total = 0_u32;
    for run in times[HEADER + 2 * WORD..].as_chunks::<8>().0 {
        let count = u32::from_be_bytes(*run.first_chunk().expect("count"));
        let ticks = u32::from_be_bytes(*run.last_chunk().expect("spacing"));
        total += count * ticks;
    }
    track_header[24..28].copy_from_slice(&total.to_be_bytes());
    let mut edit = part(b"edts").to_vec();
    let position = 2 * HEADER + 3 * WORD;
    edit[position..position + WORD].copy_from_slice(&delay.to_be_bytes());
    let brand = part(b"ftyp");
    let offset = (brand.len() + HEADER) as u32;
    let count = u32::from_be_bytes(*sizes[16..].first_chunk().expect("packet count"));
    let description = atom(b"stsd", &[&[0, 0, 0, 0, 0, 0, 0, 1][..], &entry].concat());
    let table = atom(
        b"stbl",
        &[
            description,
            times,
            words(b"stsc", &[0, 1, 1, count, 1]),
            sizes,
            words(b"stco", &[0, 1, offset]),
        ]
        .concat(),
    );
    let info = atom(b"minf", &[part(b"smhd"), part(b"dinf"), &table].concat());
    let mdia = atom(b"mdia", &[&track_header[..], part(b"hdlr"), &info].concat());
    let track = atom(b"trak", &[part(b"tkhd"), &edit, &mdia].concat());
    let header = atom(b"moov", &[part(b"mvhd"), &track].concat());
    return [brand, &atom(b"mdat", media), &header].concat();
}

/// A version-one sound description adds four big-endian words to the
/// ordinary version-zero sound fields.
/// Keep the codec's original byte order.
pub(super) fn sound(
    kind: &[u8; 4],
    extra: Option<[u32; 4]>,
    properties: &[u8],
) -> Vec<u8> {
    let mut entry = find(TEMPLATE, b"stsd")[24..52].to_vec();
    if let Some(values) = extra {
        entry[8..10].copy_from_slice(&1_u16.to_be_bytes());
        for value in values {
            entry.extend(value.to_be_bytes());
        }
    }
    entry.extend(properties);
    return atom(kind, &entry);
}

/// PCM blocks include positive and negative values from the signed WAVE fixture.
fn uncompressed(
    kind: &[u8; 4],
    width: u32,
    little: bool,
) -> Vec<u8> {
    let at = WAVE
        .windows(4)
        .position(|bytes| return bytes == b"data")
        .expect("wave data")
        + HEADER;
    let mut samples = Vec::new();
    for &word in WAVE[at..].as_chunks::<2>().0 {
        let value = i16::from_le_bytes(word);
        match width {
            2 if little => samples.extend(word),
            2 => samples.extend(value.to_be_bytes()),
            3 if little => samples.extend([0, word[0], word[1]]),
            3 => samples.extend([word[1], word[0], 0]),
            _ => {
                let sample = f32::from(value) / -f32::from(i16::MIN);
                samples.extend(if little {
                    sample.to_le_bytes()
                } else {
                    sample.to_be_bytes()
                });
            }
        }
    }
    let frame = width * 2;
    let count = samples.len() as u32 / frame;
    let entry = if width == 2 {
        sound(kind, None, &[])
    } else {
        let order = atom(b"enda", &u16::from(little).to_be_bytes());
        let wave = atom(b"wave", &[atom(b"frma", kind), order].concat());
        sound(kind, Some([1, width, frame, 2]), &wave)
    };
    return movie(
        entry,
        words(b"stts", &[0, 1, count, 1]),
        words(b"stsz", &[0, frame, count]),
        &samples,
        0,
    );
}

/// ffprobe n9.1 reports 384 bytes per MPEG-1 frame in tone.mp3,
/// the
/// first non-Xing packet at byte 237 and 1105 frames of encoder delay.
fn mpeg(quicktime: bool) -> Vec<u8> {
    let packets = &MP3[237..];
    let count = packets.len() as u32 / 384;
    let entry = if quicktime {
        sound(b".mp3", Some([1152, 0, 0, 2]), &[])
    } else {
        // MPEG-4 ES descriptor, object type 0x6b, audio stream type 5.
        // Buffer size and both bit-rate hints are optional.
        let mut data = vec![0, 0, 0, 0, 3, 21, 0, 1, 0, 4, 13, 0x6b, 0x15];
        data.extend([0; 11]);
        // Predefined ISO synchronization-layer configuration, as in FFmpeg.
        data.extend([6, 1, 2]);
        sound(b"mp4a", None, &atom(b"esds", &data))
    };
    return movie(
        entry,
        words(b"stts", &[0, 1, count, 1152]),
        words(b"stsz", &[0, 384, count]),
        packets,
        1105,
    );
}

fn flac() -> Vec<u8> {
    // FFmpeg n9.1 shows four packets at byte 8288 with the following lengths.
    let packets = &FLAC[8288..];
    let data = [&[0, 0, 0, 0, 0x80, 0, 0, 34][..], &FLAC[8..42]].concat();
    let entry = sound(b"fLaC", None, &atom(b"dfLa", &data));
    let sizes = words(b"stsz", &[0, 0, 4, 1282, 1282, 1274, 254]);
    return movie(
        entry,
        words(b"stts", &[0, 2, 3, 4608, 1, 576]),
        sizes,
        packets,
        0,
    );
}

fn aac() -> Vec<u8> {
    let wave = atom(
        b"wave",
        &[
            &atom(b"frma", b"mp4a")[..],
            &words(b"mp4a", &[0]),
            find(AAC, b"esds"),
            &atom(&[0; 4], &[]),
        ]
        .concat(),
    );
    let entry = sound(b"mp4a", Some([1024, 0, 0, 2]), &wave);
    return movie(
        entry,
        find(AAC, b"stts").to_vec(),
        find(AAC, b"stsz").to_vec(),
        &find(AAC, b"mdat")[HEADER..],
        1024,
    );
}

pub(super) fn cases() -> Vec<Case> {
    return vec![
        Case {
            name: "MOV twos",
            bytes: uncompressed(b"twos", 2, false),
            source: WAVE,
        },
        Case {
            name: "MOV sowt",
            bytes: uncompressed(b"sowt", 2, true),
            source: WAVE,
        },
        Case {
            name: "MOV in24",
            bytes: uncompressed(b"in24", 3, true),
            source: WAVE,
        },
        Case {
            name: "MOV fl32",
            bytes: uncompressed(b"fl32", 4, false),
            source: WAVE,
        },
        Case {
            name: "MOV AAC",
            bytes: aac(),
            source: AAC,
        },
        Case {
            name: "MOV MP3",
            bytes: mpeg(true),
            source: MP3,
        },
        Case {
            name: "MP4 MP3",
            bytes: mpeg(false),
            source: MP3,
        },
        Case {
            name: "MP4 FLAC",
            bytes: flac(),
            source: FLAC,
        },
    ];
}

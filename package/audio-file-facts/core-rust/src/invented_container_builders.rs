//! Invented MP4 and Matroska file builders for the package tests.

/// Builds an MP4 atom with a four-byte kind and its body.
pub(crate) fn atom(
    kind: &[u8],
    body: &[u8],
) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&((body.len() as u32) + 8).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(body);
    return out;
}

/// Builds an MP4 file with an iTunes metadata list for a few tags and a track pair.
pub(crate) fn mp4_file() -> Vec<u8> {
    let mut ilst_body: Vec<u8> = Vec::new();
    let text_tags: [([u8; 4], &str); 6] = [
        ([0xA9, b'n', b'a', b'm'], "Mp4 Song"),
        ([0xA9, b'A', b'R', b'T'], "Mp4 Artist"),
        ([0xA9, b'a', b'l', b'b'], "Mp4 Album"),
        ([0xA9, b'd', b'a', b'y'], "2021-02-03"),
        ([0xA9, b'g', b'e', b'n'], "Rock"),
        ([0xA9, b'c', b'm', b't'], "Hello"),
    ];
    for tag in text_tags.iter() {
        let mut data_body = vec![0u8, 0, 0, 1, 0, 0, 0, 0];
        data_body.extend_from_slice(tag.1.as_bytes());
        let data = atom(b"data", &data_body);
        ilst_body.extend_from_slice(&atom(&tag.0, &data));
    }
    let pair = vec![0u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 12, 0, 0];
    let pair_data = atom(b"data", &pair);
    ilst_body.extend_from_slice(&atom(b"trkn", &pair_data));
    let ilst = atom(b"ilst", &ilst_body);
    let mut meta_body = vec![0u8, 0, 0, 0];
    meta_body.extend_from_slice(&ilst);
    let meta = atom(b"meta", &meta_body);
    let udta = atom(b"udta", &meta);
    let mut mvhd_body = vec![0u8; 4];
    mvhd_body.extend_from_slice(&0u32.to_be_bytes());
    mvhd_body.extend_from_slice(&0u32.to_be_bytes());
    mvhd_body.extend_from_slice(&1000u32.to_be_bytes());
    mvhd_body.extend_from_slice(&0u32.to_be_bytes());
    mvhd_body.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    mvhd_body.extend_from_slice(&0x0100u16.to_be_bytes());
    let mvhd = atom(b"mvhd", &mvhd_body);
    let mut moov_body = mvhd;
    moov_body.extend_from_slice(&udta);
    let moov = atom(b"moov", &moov_body);
    let ftyp = atom(b"ftyp", b"M4A \0\0\0\0");
    let mut out = ftyp;
    out.extend_from_slice(&moov);
    return out;
}

/// Appends an EBML element with an eight-byte size.
pub(crate) fn ebml(
    id: &[u8],
    payload: &[u8],
) -> Vec<u8> {
    let mut out = id.to_vec();
    out.push(0x01);
    let size = payload.len() as u64;
    for shift in (0..7).rev() {
        out.push(((size >> (shift * 8)) & 0xff) as u8);
    }
    out.extend_from_slice(payload);
    return out;
}

/// Appends an EBML unsigned integer element.
pub(crate) fn ebml_uint(
    id: &[u8],
    value: u64,
) -> Vec<u8> {
    let mut payload: Vec<u8> = Vec::new();
    let mut started = false;
    for shift in (0..8).rev() {
        let byte = ((value >> (shift * 8)) & 0xff) as u8;
        if byte != 0 || started || shift == 0 {
            started = true;
            payload.push(byte);
        }
    }
    return ebml(id, &payload);
}

/// Appends an EBML string element.
pub(crate) fn ebml_string(
    id: &[u8],
    text: &str,
) -> Vec<u8> {
    return ebml(id, text.as_bytes());
}

/// Builds a small Matroska file with an audio PCM track and TITLE and ARTIST tags.
pub(crate) fn mkv_file() -> Vec<u8> {
    return mkv_document("matroska", "Mkv Song");
}

/// Builds a small WebM file with an audio PCM track and TITLE and ARTIST tags.
pub(crate) fn webm_file() -> Vec<u8> {
    return mkv_document("webm", "Webm Song");
}

/// Builds a small Matroska film with a moving picture track and one sound track of `audio_codec`.
pub(crate) fn mkv_film_file(audio_codec: &str) -> Vec<u8> {
    let ebml_header = ebml(
        &[0x1A, 0x45, 0xDF, 0xA3],
        &ebml_string(&[0x42, 0x82], "matroska"),
    );
    let mut info_payload = ebml_string(&[0x4D, 0x80], "test");
    info_payload.extend_from_slice(&ebml_string(&[0x57, 0x41], "test"));
    info_payload.extend_from_slice(&ebml(&[0x44, 0x89], &5000.0f64.to_be_bytes()));
    let info = ebml(&[0x15, 0x49, 0xA9, 0x66], &info_payload);
    let mut video_payload = ebml_uint(&[0xB0], 640);
    video_payload.extend_from_slice(&ebml_uint(&[0xBA], 480));
    let mut video_track = ebml_uint(&[0xD7], 1);
    video_track.extend_from_slice(&ebml_uint(&[0x73, 0xC5], 1));
    video_track.extend_from_slice(&ebml_uint(&[0x83], 1));
    video_track.extend_from_slice(&ebml_string(&[0x86], "V_VP9"));
    video_track.extend_from_slice(&ebml(&[0xE0], &video_payload));
    let mut audio_payload = ebml(&[0xB5], &48_000.0f64.to_be_bytes());
    audio_payload.extend_from_slice(&ebml_uint(&[0x9F], 2));
    audio_payload.extend_from_slice(&ebml_uint(&[0x62, 0x64], 16));
    let mut audio_track = ebml_uint(&[0xD7], 2);
    audio_track.extend_from_slice(&ebml_uint(&[0x73, 0xC5], 2));
    audio_track.extend_from_slice(&ebml_uint(&[0x83], 2));
    audio_track.extend_from_slice(&ebml_string(&[0x86], audio_codec));
    audio_track.extend_from_slice(&ebml(&[0xE1], &audio_payload));
    let mut tracks_payload = ebml(&[0xAE], &video_track);
    tracks_payload.extend_from_slice(&ebml(&[0xAE], &audio_track));
    let tracks = ebml(&[0x16, 0x54, 0xAE, 0x6B], &tracks_payload);
    let cluster = ebml(&[0x1F, 0x43, 0xB6, 0x75], &[]);
    let mut segment_payload = info;
    segment_payload.extend_from_slice(&tracks);
    segment_payload.extend_from_slice(&cluster);
    let segment = ebml(&[0x18, 0x53, 0x80, 0x67], &segment_payload);
    let mut out = ebml_header;
    out.extend_from_slice(&segment);
    return out;
}

/// Builds a small Matroska-family file with the DocType `doc_type`.
fn mkv_document(
    doc_type: &str,
    title: &str,
) -> Vec<u8> {
    let ebml_header = ebml(
        &[0x1A, 0x45, 0xDF, 0xA3],
        &ebml_string(&[0x42, 0x82], doc_type),
    );
    let mut info_payload = ebml_string(&[0x4D, 0x80], "test");
    info_payload.extend_from_slice(&ebml_string(&[0x57, 0x41], "test"));
    // Duration in Segment ticks: 5000 ms with the default 1 ms TimestampScale.
    info_payload.extend_from_slice(&ebml(&[0x44, 0x89], &5000.0f64.to_be_bytes()));
    let info = ebml(&[0x15, 0x49, 0xA9, 0x66], &info_payload);
    let mut audio_payload = ebml(&[0xB5], &48_000.0f64.to_be_bytes());
    audio_payload.extend_from_slice(&ebml_uint(&[0x9F], 2));
    audio_payload.extend_from_slice(&ebml_uint(&[0x62, 0x64], 16));
    let mut track_payload = ebml_uint(&[0xD7], 1);
    track_payload.extend_from_slice(&ebml_uint(&[0x73, 0xC5], 1));
    track_payload.extend_from_slice(&ebml_uint(&[0x83], 2));
    track_payload.extend_from_slice(&ebml_string(&[0x86], "A_PCM/INT/LIT"));
    track_payload.extend_from_slice(&ebml(&[0xE1], &audio_payload));
    let track_entry = ebml(&[0xAE], &track_payload);
    let tracks_payload = ebml(&[0x16, 0x54, 0xAE, 0x6B], &track_entry);
    let mut simple_title = ebml_string(&[0x45, 0xA3], "TITLE");
    simple_title.extend_from_slice(&ebml_string(&[0x44, 0x87], title));
    let mut simple_artist = ebml_string(&[0x45, 0xA3], "ARTIST");
    simple_artist.extend_from_slice(&ebml_string(&[0x44, 0x87], "Mkv Artist"));
    let targets = ebml(&[0x63, 0xC0], &ebml_uint(&[0x68, 0xCA], 30));
    let mut tag_payload = targets;
    tag_payload.extend_from_slice(&ebml(&[0x67, 0xC8], &simple_title));
    tag_payload.extend_from_slice(&ebml(&[0x67, 0xC8], &simple_artist));
    let tags = ebml(
        &[0x12, 0x54, 0xC3, 0x67],
        &ebml(&[0x73, 0x73], &tag_payload),
    );
    let cluster = ebml(&[0x1F, 0x43, 0xB6, 0x75], &[]);
    let mut segment_payload = info;
    segment_payload.extend_from_slice(&tracks_payload);
    segment_payload.extend_from_slice(&tags);
    segment_payload.extend_from_slice(&cluster);
    let segment = ebml(&[0x18, 0x53, 0x80, 0x67], &segment_payload);
    let mut out = ebml_header;
    out.extend_from_slice(&segment);
    return out;
}

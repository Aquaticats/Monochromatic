//! Invented Matroska files for the shared seek tests.
//! Each carries one PCM sound track whose packets last ten milliseconds.

/// Whether the invented file carries cues and,
/// if so,
/// their relative positions.
#[derive(Clone, Copy)]
pub(crate) enum Cues {
    /// No Cues element.
    None,
    /// Cues with time and cluster position only.
    WithoutRelative,
    /// Cues with a relative block position too,
    /// as ffmpeg writes them.
    WithRelative,
}

/// How an invented file is laid out.
#[derive(Clone, Copy)]
pub(crate) struct Layout {
    /// Number of clusters.
    pub(crate) clusters: usize,
    /// Cues flavour.
    pub(crate) cues: Cues,
    /// Number of equal frames in one laced block,
    /// or one for no lacing.
    pub(crate) laces: usize,
    /// Sample rate in hertz;
    /// each cluster spans exactly one second.
    pub(crate) rate: u32,
    /// Number of channels.
    pub(crate) channels: u16,
}

/// The bytes of one invented file and its cluster size in bytes.
pub(crate) struct InventedFile {
    /// File bytes.
    pub(crate) bytes: Vec<u8>,
    /// Length of one whole cluster element.
    pub(crate) cluster_bytes: usize,
}

/// Wraps an EBML element with an eight-byte size.
fn ebml(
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

/// Encodes an EBML unsigned integer element.
fn ebml_uint(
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

/// Encodes an EBML string element.
fn ebml_string(
    id: &[u8],
    text: &str,
) -> Vec<u8> {
    return ebml(id, text.as_bytes());
}

/// Encodes an EBML unsigned integer with a fixed byte width.
fn ebml_uint_fixed(
    id: &[u8],
    value: u64,
    width: usize,
) -> Vec<u8> {
    let mut payload: Vec<u8> = vec![0; width];
    for (index, byte) in payload.iter_mut().enumerate() {
        *byte = ((value >> ((width - 1 - index) * 8)) & 0xff) as u8;
    }
    return ebml(id, &payload);
}

/// Encodes an EBML float element.
fn ebml_float(
    id: &[u8],
    value: f64,
) -> Vec<u8> {
    return ebml(id, &value.to_be_bytes());
}

/// Builds one SimpleBlock payload with optional fixed-size lacing.
fn block_bytes(
    relative_ms: i16,
    laces: usize,
    layout: Layout,
    first: usize,
) -> Vec<u8> {
    let mut payload: Vec<u8> = vec![0x81];
    payload.extend_from_slice(&relative_ms.to_be_bytes());
    if laces == 1 {
        payload.push(0x80);
    } else {
        payload.push(0x84);
        payload.push((laces - 1) as u8);
    }
    // Each frame carries its own absolute number. The first channel holds
    // the low word. Stereo recordings add the high word for long seeks.
    let count = layout.rate as usize / 100 * laces;
    for index in first..first + count {
        payload.extend_from_slice(&(index as u16).to_le_bytes());
        if layout.channels == 2 {
            payload.extend_from_slice(&((index >> u16::BITS) as u16).to_le_bytes());
        }
    }
    return ebml(&[0xA3], &payload);
}

/// Builds the Cues element with one point for each cluster,
/// or nothing when the file has none.
/// `first_cluster` is the place in the segment where the first cluster starts.
fn cues_element(
    cues: Cues,
    clusters: &[Vec<u8>],
    first_blocks: &[usize],
    first_cluster: usize,
) -> Vec<u8> {
    if matches!(cues, Cues::None) {
        return Vec::new();
    }
    let mut cues_body: Vec<u8> = Vec::new();
    let mut cluster_offset = first_cluster;
    for (index, (cluster, first_block)) in clusters.iter().zip(first_blocks).enumerate() {
        let mut positions = ebml_uint(&[0xF7], 1);
        positions.extend(ebml_uint_fixed(&[0xF1], cluster_offset as u64, 4));
        if matches!(cues, Cues::WithRelative) {
            positions.extend(ebml_uint_fixed(&[0xF0], *first_block as u64, 4));
        }
        let mut point = ebml_uint_fixed(&[0xB3], (index * 1000) as u64, 4);
        point.extend(ebml(&[0xB7], &positions));
        cues_body.extend(ebml(&[0xBB], &point));
        cluster_offset += cluster.len();
    }
    return ebml(&[0x1C, 0x53, 0xBB, 0x6B], &cues_body);
}

/// Builds an invented Matroska file from `layout`.
pub(crate) fn build(layout: Layout) -> InventedFile {
    return build_with_tick_error(layout, 0);
}

/// Timestamps rounded by a muxer can differ from the sample clock by a tick.
/// Cues still identify the original cluster byte positions.
pub(crate) fn build_with_tick_error(
    layout: Layout,
    extra_tick: u64,
) -> InventedFile {
    let blocks_per_cluster = 100 / layout.laces;
    let mut header = ebml(&[0x1A, 0x45, 0xDF, 0xA3], &{
        let mut body = ebml_uint(&[0x42, 0x86], 1);
        body.extend(ebml_uint(&[0x42, 0xF7], 1));
        body.extend(ebml_uint(&[0x42, 0xF2], 4));
        body.extend(ebml_uint(&[0x42, 0xF3], 8));
        body.extend(ebml_string(&[0x42, 0x82], "matroska"));
        body.extend(ebml_uint(&[0x42, 0x87], 4));
        body.extend(ebml_uint(&[0x42, 0x85], 2));
        body
    });
    let mut info_body = ebml_uint(&[0x2A, 0xD7, 0xB1], 1_000_000);
    info_body.extend(ebml_string(&[0x4D, 0x80], "test"));
    info_body.extend(ebml_string(&[0x57, 0x41], "test"));
    info_body.extend(ebml_float(&[0x44, 0x89], (layout.clusters * 1000) as f64));
    let info = ebml(&[0x15, 0x49, 0xA9, 0x66], &info_body);
    let mut track_body = ebml_uint(&[0xD7], 1);
    track_body.extend(ebml_uint(&[0x73, 0xC5], 1));
    track_body.extend(ebml_uint(&[0x83], 2));
    track_body.extend(ebml_string(&[0x86], "A_PCM/INT/LIT"));
    track_body.extend(ebml_uint(&[0x23, 0xE3, 0x83], 10_000_000));
    let mut audio_body = ebml_float(&[0xB5], f64::from(layout.rate));
    audio_body.extend(ebml_uint(&[0x9F], u64::from(layout.channels)));
    audio_body.extend(ebml_uint(&[0x62, 0x64], 16));
    track_body.extend(ebml(&[0xE1], &audio_body));
    let tracks = ebml(&[0x16, 0x54, 0xAE, 0x6B], &ebml(&[0xAE], &track_body));
    let mut clusters: Vec<Vec<u8>> = Vec::new();
    let mut cluster_first_blocks: Vec<usize> = Vec::new();
    let mut cluster_bytes = 0;
    for cluster_index in 0..layout.clusters {
        let correction = if cluster_index == 0 { 0 } else { extra_tick };
        let timestamp = ebml_uint(&[0xe7], (cluster_index * 1000) as u64 + correction);
        cluster_first_blocks.push(timestamp.len());
        let mut cluster_body = timestamp;
        for block_index in 0..blocks_per_cluster {
            let relative = (block_index * 10 * layout.laces) as i16;
            let first = cluster_index * layout.rate as usize
                + block_index * layout.laces * (layout.rate as usize / 100);
            cluster_body.extend(block_bytes(relative, layout.laces, layout, first));
        }
        let cluster = ebml(&[0x1F, 0x43, 0xB6, 0x75], &cluster_body);
        cluster_bytes = cluster.len();
        clusters.push(cluster);
    }
    // Every number in the cues has a fixed width, so a first pass with any place gives their length.
    let cues_length = cues_element(layout.cues, &clusters, &cluster_first_blocks, 0).len();
    let first_cluster = info.len() + tracks.len() + cues_length;
    let cues = cues_element(layout.cues, &clusters, &cluster_first_blocks, first_cluster);
    let mut segment_body = info;
    segment_body.extend_from_slice(&tracks);
    segment_body.extend_from_slice(&cues);
    for cluster in clusters {
        segment_body.extend_from_slice(&cluster);
    }
    header.extend(ebml(&[0x18, 0x53, 0x80, 0x67], &segment_body));
    return InventedFile {
        bytes: header,
        cluster_bytes,
    };
}

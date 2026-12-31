//! Stream ISO/IEC 14496-12 movie fragments while retaining a compact seek index.
//! Section 4 of the W3C ISO BMFF byte stream format describes media segments.
//! Check each selected track run against mdat before publishing any offsets.
//! Compare FFmpeg n9.1 libavformat/mov.c and the pinned fork's stream.rs.

use super::{
    boxes::{
        child,
        field,
        next,
        required,
        word,
    },
    invalid,
    root::{
        self,
        Movie,
    },
    unsupported,
};
use crate::mp4_clock::Clock;
use std::{
    collections::HashMap,
    io::{
        self,
        Read,
        Seek,
    },
};

#[path = "mp4_fragment_duration.rs"]
mod duration;
#[path = "mp4_fragment_runs.rs"]
mod runs;

struct TrackDefaults {
    description: u32,
    duration: u32,
    size: u32,
}

/// Data not yet visible to the packet reader.
/// A cancelled header read
/// discards only this fragment and leaves the preceding index intact.
struct PendingFragment {
    next_packet: u32,
    largest_packet: usize,
    packet_runs: Vec<runs::TrackRun>,
    timing_runs: Vec<(u32, u32)>,
    next_tick: u64,
    decode_origin: Option<u64>,
}

impl PendingFragment {
    fn add_timing(
        &mut self,
        count: u32,
        delta: u32,
    ) -> io::Result<()> {
        if let Some((length, previous)) = self.timing_runs.last_mut()
            && *previous == delta
        {
            let Some(next_length) = length.checked_add(count) else {
                return Err(invalid("MP4 run count overflow"));
            };
            *length = next_length;
        } else {
            self.timing_runs.try_reserve(1).map_err(io::Error::other)?;
            self.timing_runs.push((count, delta));
        }
        let Some(next_tick) = self
            .next_tick
            .checked_add(u64::from(count) * u64::from(delta))
        else {
            return Err(invalid("MP4 fragment time overflow"));
        };
        self.next_tick = next_tick;
        return Ok(());
    }

    /// The first decode time can be nonzero for an excerpt.
    /// Subsequent
    /// fragments must be continuous on that same time base.
    fn check_time(
        &mut self,
        bytes: &[u8],
    ) -> io::Result<()> {
        let time = match word(bytes, 0)? {
            0 if bytes.len() == 8 => u64::from(word(bytes, 4)?),
            0x0100_0000 if bytes.len() == 12 => u64::from_be_bytes(field(bytes, 4)?),
            _ => return Err(invalid("invalid MP4 fragment decode time")),
        };
        let origin = self
            .decode_origin
            .get_or_insert(if self.next_packet == 0 { time } else { 0 });
        if time.checked_sub(*origin) != Some(self.next_tick) {
            return Err(unsupported("discontinuous MP4 fragment time"));
        }
        return Ok(());
    }
}

pub(super) struct Fragments {
    track_defaults: HashMap<u32, TrackDefaults>,
    selected: u32,
    file_origin: u64,
    next_box: u64,
    source_limit: u64,
    decode_origin: Option<u64>,
    packet_limit: usize,
    allowance: usize,
    packet_runs: Vec<runs::TrackRun>,
    pub(super) largest_packet: usize,
    pub(super) duration_hint: Option<u64>,
    pub(super) seek_target: Option<u64>,
}

impl Fragments {
    pub(super) fn new(
        movie: &Movie,
        extensions: &[u8],
        selected: u32,
        clock: &Clock,
        media_header: &[u8],
        packet_limit: usize,
        allowance: usize,
    ) -> io::Result<Self> {
        let mut track_defaults = HashMap::new();
        let mut boxes = extensions;
        while let Some((tag, body)) = next(&mut boxes)? {
            if &tag != b"trex" {
                continue;
            }
            if body.len() != size_of::<[u32; 6]>() || word(body, 0)? != 0 {
                return Err(invalid("invalid MP4 track defaults"));
            }
            let id = word(body, 4)?;
            let defaults = TrackDefaults {
                description: word(body, 8)?,
                duration: word(body, 12)?,
                size: word(body, 16)?,
            };
            track_defaults.try_reserve(1).map_err(io::Error::other)?;
            if id == 0 || track_defaults.insert(id, defaults).is_some() {
                return Err(invalid("duplicate or zero MP4 track id"));
            }
        }
        if !track_defaults.contains_key(&selected) {
            return Err(invalid("missing MP4 audio track defaults"));
        }
        let movie_rate = super::rate(required(&movie.metadata, b"mvhd")?)?;
        let hint = duration::hint(
            clock,
            selected,
            &movie.indices,
            movie.limit,
            extensions,
            movie_rate,
            media_header,
        )?;
        return Ok(Self {
            track_defaults,
            selected,
            file_origin: movie.origin,
            next_box: movie.at,
            source_limit: movie.limit,
            decode_origin: None,
            packet_limit,
            allowance,
            packet_runs: Vec::new(),
            largest_packet: 0,
            duration_hint: hint,
            seek_target: None,
        });
    }

    pub(super) fn packet_range(
        &self,
        number: u32,
    ) -> Option<(u64, usize)> {
        let mut low = 0;
        let mut high = self.packet_runs.len();
        while low < high {
            let middle = low + (high - low) / 2;
            if self.packet_runs[middle].first_packet <= number {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        let Some(index) = low.checked_sub(1) else {
            return None;
        };
        return Some(self.packet_runs[index].packet_range(number));
    }

    pub(super) fn finished(&self) -> bool {
        return self.next_box >= self.source_limit;
    }

    fn parse_fragment(
        &self,
        mut boxes: &[u8],
        at: u64,
        clock: &Clock,
    ) -> io::Result<PendingFragment> {
        let mut pending = PendingFragment {
            next_packet: clock.packet_count(),
            largest_packet: 0,
            packet_runs: Vec::new(),
            timing_runs: Vec::new(),
            next_tick: clock.ticks(),
            decode_origin: self.decode_origin,
        };
        let mfhd = required(boxes, b"mfhd")?;
        if mfhd.len() != size_of::<[u32; 2]>() || word(mfhd, 0)? != 0 {
            return Err(invalid("invalid MP4 movie fragment header"));
        }
        let mut implicit = at;
        let mut found = false;
        while let Some((tag, body)) = next(&mut boxes)? {
            if &tag != b"traf" {
                continue;
            }
            found = true;
            let head = required(body, b"tfhd")?;
            let track = word(head, 4)?;
            let selected = track == self.selected;
            let Some(defaults) = self.track_defaults.get(&track) else {
                return Err(invalid("unknown MP4 track fragment"));
            };
            let mut state = runs::TrackFragment::parse(
                head,
                defaults,
                selected,
                self.file_origin,
                at,
                implicit,
            )?;
            if selected {
                if child(body, b"senc")?.is_some() {
                    return Err(unsupported("encrypted MP4 track fragment"));
                }
                if let Some(time) = child(body, b"tfdt")? {
                    pending.check_time(time)?;
                }
            }
            let mut fields = body;
            while let Some((name, run)) = next(&mut fields)? {
                if &name == b"trun" {
                    state.add_run(run, &mut pending, self.packet_limit)?;
                }
            }
            implicit = state.next_offset;
        }
        if !found {
            return Err(invalid("MP4 fragment contains no tracks"));
        }
        return Ok(pending);
    }

    /// What:
    /// Read through the next audio fragment,
    /// skipping unrelated payloads.
    /// Why:
    /// Video-only fragments may intervene.
    /// Every selected byte must be
    /// backed by a declared media box,
    /// even across multiple media boxes.
    /// In TypeScript,
    /// `commit(verify(await readNextFragment()))`.
    pub(super) fn extend<R: Read + Seek>(
        &mut self,
        input: &mut R,
        clock: &mut Clock,
    ) -> io::Result<()> {
        let mut at = self.next_box;
        while let Some(item) = root::next_box(input, at, &mut self.source_limit)? {
            let start = at;
            at = item.body.end;
            match &item.kind {
                b"moof" => {}
                b"moov" | b"ftyp" => return Err(unsupported("chained MP4 movies")),
                _ => continue,
            }
            let mut bytes = Vec::new();
            root::append(input, &mut bytes, at - item.body.start, self.allowance)?;
            let pending = self.parse_fragment(&bytes, start, clock)?;
            if pending.packet_runs.is_empty() {
                continue;
            }
            let mut floor = at;
            let mut end = at;
            for run in &pending.packet_runs {
                while run.start_offset >= end {
                    let Some(data) = root::header(input, at, self.source_limit)? else {
                        return Err(invalid("missing MP4 fragment media"));
                    };
                    at = data.body.end;
                    match &data.kind {
                        b"mdat" => {
                            floor = data.body.start;
                            end = data.body.end;
                        }
                        b"moof" | b"moov" | b"ftyp" => {
                            return Err(invalid("missing MP4 fragment data"));
                        }
                        _ => {}
                    }
                }
                if run.start_offset < floor || run.end_offset > end {
                    return Err(invalid("MP4 fragment packet outside media data"));
                }
            }
            self.packet_runs
                .try_reserve(pending.packet_runs.len())
                .map_err(io::Error::other)?;
            clock.extend(&pending.timing_runs)?;
            self.next_box = at;
            self.decode_origin = pending.decode_origin;
            self.largest_packet = self.largest_packet.max(pending.largest_packet);
            self.packet_runs.extend(pending.packet_runs);
            return Ok(());
        }
        self.next_box = self.source_limit;
        return Ok(());
    }
}

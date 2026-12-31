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

struct Defaults {
    description: u32,
    duration: u32,
    size: u32,
}

/// Data not yet visible to the packet reader.
/// A cancelled header read
/// discards only this fragment and leaves the preceding index intact.
struct Pending {
    number: u32,
    largest: usize,
    runs: Vec<runs::Run>,
    times: Vec<(u32, u32)>,
    tick: u64,
    origin_tick: Option<u64>,
}

impl Pending {
    fn timing(
        &mut self,
        count: u32,
        delta: u32,
    ) -> io::Result<()> {
        if let Some((length, previous)) = self.times.last_mut()
            && *previous == delta
        {
            let Some(next_length) = length.checked_add(count) else {
                return Err(invalid("MP4 run count overflow"));
            };
            *length = next_length;
        } else {
            self.times.try_reserve(1).map_err(io::Error::other)?;
            self.times.push((count, delta));
        }
        let Some(next_tick) = self.tick.checked_add(u64::from(count) * u64::from(delta)) else {
            return Err(invalid("MP4 fragment time overflow"));
        };
        self.tick = next_tick;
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
            .origin_tick
            .get_or_insert(if self.number == 0 { time } else { 0 });
        if time.checked_sub(*origin) != Some(self.tick) {
            return Err(unsupported("discontinuous MP4 fragment time"));
        }
        return Ok(());
    }
}

pub(super) struct Fragments {
    tracks: HashMap<u32, Defaults>,
    selected: u32,
    origin: u64,
    at: u64,
    limit: u64,
    origin_tick: Option<u64>,
    packet_limit: usize,
    allowance: usize,
    runs: Vec<runs::Run>,
    pub(super) largest: usize,
    pub(super) hint: Option<u64>,
    pub(super) target: Option<u64>,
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
        let mut tracks = HashMap::new();
        let mut boxes = extensions;
        while let Some((tag, body)) = next(&mut boxes)? {
            if &tag != b"trex" {
                continue;
            }
            if body.len() != size_of::<[u32; 6]>() || word(body, 0)? != 0 {
                return Err(invalid("invalid MP4 track defaults"));
            }
            let id = word(body, 4)?;
            let defaults = Defaults {
                description: word(body, 8)?,
                duration: word(body, 12)?,
                size: word(body, 16)?,
            };
            tracks.try_reserve(1).map_err(io::Error::other)?;
            if id == 0 || tracks.insert(id, defaults).is_some() {
                return Err(invalid("duplicate or zero MP4 track id"));
            }
        }
        if !tracks.contains_key(&selected) {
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
            tracks,
            selected,
            origin: movie.origin,
            at: movie.at,
            limit: movie.limit,
            origin_tick: None,
            packet_limit,
            allowance,
            runs: Vec::new(),
            largest: 0,
            hint,
            target: None,
        });
    }

    pub(super) fn get(
        &self,
        number: u32,
    ) -> Option<(u64, usize)> {
        let mut low = 0;
        let mut high = self.runs.len();
        while low < high {
            let middle = low + (high - low) / 2;
            if self.runs[middle].first <= number {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        let Some(index) = low.checked_sub(1) else {
            return None;
        };
        return Some(self.runs[index].get(number));
    }

    pub(super) fn finished(&self) -> bool {
        return self.at >= self.limit;
    }

    fn parse(
        &self,
        mut boxes: &[u8],
        at: u64,
        clock: &Clock,
    ) -> io::Result<Pending> {
        let mut pending = Pending {
            number: clock.packet_count(),
            largest: 0,
            runs: Vec::new(),
            times: Vec::new(),
            tick: clock.ticks(),
            origin_tick: self.origin_tick,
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
            let Some(defaults) = self.tracks.get(&track) else {
                return Err(invalid("unknown MP4 track fragment"));
            };
            let mut state =
                runs::Track::parse(head, defaults, selected, self.origin, at, implicit)?;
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
                    state.add(run, &mut pending, self.packet_limit)?;
                }
            }
            implicit = state.next;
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
        let mut at = self.at;
        while let Some(item) = root::next_box(input, at, &mut self.limit)? {
            let start = at;
            at = item.body.end;
            match &item.kind {
                b"moof" => {}
                b"moov" | b"ftyp" => return Err(unsupported("chained MP4 movies")),
                _ => continue,
            }
            let mut bytes = Vec::new();
            root::append(input, &mut bytes, at - item.body.start, self.allowance)?;
            let pending = self.parse(&bytes, start, clock)?;
            if pending.runs.is_empty() {
                continue;
            }
            let mut floor = at;
            let mut end = at;
            for run in &pending.runs {
                while run.start >= end {
                    let Some(data) = root::header(input, at, self.limit)? else {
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
                if run.start < floor || run.end > end {
                    return Err(invalid("MP4 fragment packet outside media data"));
                }
            }
            self.runs
                .try_reserve(pending.runs.len())
                .map_err(io::Error::other)?;
            clock.extend(&pending.times)?;
            self.at = at;
            self.origin_tick = pending.origin_tick;
            self.largest = self.largest.max(pending.largest);
            self.runs.extend(pending.runs);
            return Ok(());
        }
        self.at = self.limit;
        return Ok(());
    }
}

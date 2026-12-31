//! Handle compound fields and the raw aliases used by the player before consulting the tag dictionary.

/// Share typed values with the tag readers.
use crate::tag_values::StandardTag;

/// Normalizes a raw key:
/// upper case,
/// with spaces,
/// underscores and hyphens equal.
fn normalized_key(key: &str) -> String {
    let mut out = String::with_capacity(key.len());
    for ch in key.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_uppercase());
        } else if ch == ' ' || ch == '_' || ch == '-' {
            out.push('_');
        } else {
            out.push(ch);
        }
    }
    return out;
}

/// Parses an m-of-n pair value into its number and total strings.
fn split_pair(value: &str) -> (String, Option<String>) {
    let trimmed = value.trim();
    match trimmed.split_once('/') {
        Some((number, total)) => {
            return (number.trim().to_string(), Some(total.trim().to_string()));
        }
        None => return (trimmed.to_string(), None),
    }
}

/// Returns the standard tags a raw key and value mean,
/// empty when the name belongs to no known meaning.
pub(crate) fn raw_key_standards(
    key: &str,
    value: &str,
) -> Vec<StandardTag> {
    let normalized = normalized_key(key);
    let text = value.to_string();
    return match normalized.as_str() {
        "TBPM" | "TEMPO" | "BPM" => {
            let parsed = text.trim().parse::<u64>().ok();
            match parsed {
                Some(bpm) => vec![StandardTag::Bpm(bpm)],
                None => Vec::new(),
            }
        }
        "TKEY" | "KEY" | "INITIALKEY" | "INITIAL_KEY" => {
            vec![StandardTag::InitialKey(text.into())]
        }
        "TITLE" | "TIT2" => vec![StandardTag::TrackTitle(text.into())],
        "ARTIST" | "TPE1" => vec![StandardTag::Artist(text.into())],
        "ALBUM" | "TALB" => vec![StandardTag::Album(text.into())],
        "ALBUMARTIST" | "ALBUM_ARTIST" | "TPE2" => vec![StandardTag::AlbumArtist(text.into())],
        "TRACKNUMBER" | "TRACK" | "TRCK" => {
            let (number, total_value) = split_pair(&text);
            let mut tags = Vec::new();
            if let Ok(parsed) = number.parse::<u64>() {
                tags.push(StandardTag::TrackNumber(parsed));
            }
            if let Some(total_text) = total_value
                && let Ok(parsed) = total_text.parse::<u64>()
            {
                tags.push(StandardTag::TrackTotal(parsed));
            }
            tags
        }
        "TRACKTOTAL" | "TOTALTRACKS" => {
            let parsed = text.trim().parse::<u64>().ok();
            match parsed {
                Some(total) => vec![StandardTag::TrackTotal(total)],
                None => Vec::new(),
            }
        }
        "DISCNUMBER" | "DISC" | "DISK" | "TPOS" => {
            let (number, total_value) = split_pair(&text);
            let mut tags = Vec::new();
            if let Ok(parsed) = number.parse::<u64>() {
                tags.push(StandardTag::DiscNumber(parsed));
            }
            if let Some(total_text) = total_value
                && let Ok(parsed) = total_text.parse::<u64>()
            {
                tags.push(StandardTag::DiscTotal(parsed));
            }
            tags
        }
        "DISCTOTAL" | "TOTALDISCS" => {
            let parsed = text.trim().parse::<u64>().ok();
            match parsed {
                Some(total) => vec![StandardTag::DiscTotal(total)],
                None => Vec::new(),
            }
        }
        "DATE" | "TDRC" => vec![StandardTag::RecordingDate(text.into())],
        "TDRL" => vec![StandardTag::ReleaseTime(text.into())],
        "YEAR" | "TYER" => {
            let parsed = text.trim().parse::<u16>().ok();
            match parsed {
                Some(year) => vec![StandardTag::RecordingYear(year)],
                None => Vec::new(),
            }
        }
        "GENRE" | "TCON" => vec![StandardTag::Genre(text.into())],
        "COMMENT" => vec![StandardTag::Comment(text.into())],
        "COMPOSER" | "TCOM" => vec![StandardTag::Composer(text.into())],
        "ENCODER" | "TSSE" => vec![StandardTag::Encoder(text.into())],
        "ENCODER_SETTINGS" | "ENCODING" => vec![StandardTag::EncoderSettings(text.into())],
        "ENCODEDBY" | "ENCODED_BY" | "TENC" => vec![StandardTag::EncodedBy(text.into())],
        "COPYRIGHT" | "TCOP" => vec![StandardTag::Copyright(text.into())],
        "LABEL" | "PUBLISHER" | "ORGANIZATION" | "TPUB" => {
            vec![StandardTag::Label(text.into())]
        }
        "LYRICIST" | "TEXT" => vec![StandardTag::Lyricist(text.into())],
        "LYRICS" | "UNSYNCEDLYRICS" => vec![StandardTag::Lyrics(text.into())],
        "TIT1" => vec![StandardTag::Grouping(text.into())],
        "TFLT" | "TMED" | "MEDIA" => vec![StandardTag::MediaFormat(text.into())],
        "TDOR" => vec![StandardTag::OriginalReleaseDate(text.into())],
        "TSRC" | "ISRC" => vec![StandardTag::IdentIsrc(text.into())],
        "ACOUSTID_FINGERPRINT" | "ACOUSTIDFINGERPRINT" => {
            vec![StandardTag::AcoustIdFingerprint(text.into())]
        }
        "ACOUSTID_ID" | "ACOUSTIDID" | "ACOUSTID" => {
            vec![StandardTag::AcoustIdId(text.into())]
        }
        "PURL" | "URL" => vec![StandardTag::Url(text.into())],
        "SYNOPSIS" => vec![StandardTag::Synopsis(text.into())],
        "TPE3" => vec![StandardTag::Conductor(text.into())],
        "TPE4" => vec![StandardTag::Remixer(text.into())],
        "TLAN" => vec![StandardTag::Language(text.into())],
        "TMOO" => vec![StandardTag::Mood(text.into())],
        "TSOA" => vec![StandardTag::SortAlbum(text.into())],
        "TSOP" => vec![StandardTag::SortArtist(text.into())],
        "TSOT" => vec![StandardTag::SortTrackTitle(text.into())],
        _ => crate::tag_dictionary::lookup(&normalized, value)
            .into_iter()
            .collect(),
    };
}

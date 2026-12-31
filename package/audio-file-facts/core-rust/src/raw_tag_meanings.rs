//! Handle compound fields and the raw aliases used by the player before consulting the tag dictionary.

/// Share typed values with the tag readers.
use crate::tag_values::StandardTag;
use std::borrow::Cow;

/// Normalizes a raw key:
/// upper case,
/// with spaces,
/// underscores and hyphens equal.
fn normalized_key(key: &str) -> Cow<'_, str> {
    // Most readers already supply canonical keys. Avoid a second owned
    // copy when uppercasing and separator replacement would do nothing.
    if !key
        .bytes()
        .any(|b| return b.is_ascii_lowercase() || matches!(b, b' ' | b'-'))
    {
        return Cow::Borrowed(key);
    }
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
    return Cow::Owned(out);
}

/// Parses an m-of-n pair value into its number and total strings.
fn split_pair(value: &str) -> (&str, Option<&str>) {
    return match value.split_once('/') {
        Some((number, total)) => (number.trim(), Some(total.trim())),
        None => (value.trim(), None),
    };
}

/// Returns the standard tags a raw key and value mean,
/// empty when the name belongs to no known meaning.
pub(crate) fn raw_key_standards(
    key: &str,
    value: &str,
) -> Vec<StandardTag> {
    let normalized = normalized_key(key);
    let text = || return value.to_owned().into();
    return match normalized.as_ref() {
        "TBPM" | "TEMPO" | "BPM" => {
            let parsed = value.trim().parse::<u64>().ok();
            match parsed {
                Some(bpm) => vec![StandardTag::Bpm(bpm)],
                None => Vec::new(),
            }
        }
        "TKEY" | "KEY" | "INITIALKEY" | "INITIAL_KEY" => {
            vec![StandardTag::InitialKey(text())]
        }
        "TITLE" | "TIT2" => vec![StandardTag::TrackTitle(text())],
        "ARTIST" | "TPE1" => vec![StandardTag::Artist(text())],
        "ALBUM" | "TALB" => vec![StandardTag::Album(text())],
        "ALBUMARTIST" | "ALBUM_ARTIST" | "TPE2" => vec![StandardTag::AlbumArtist(text())],
        "TRACKNUMBER" | "TRACK" | "TRCK" => {
            let (number, total_value) = split_pair(value);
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
            let parsed = value.trim().parse::<u64>().ok();
            match parsed {
                Some(total) => vec![StandardTag::TrackTotal(total)],
                None => Vec::new(),
            }
        }
        "DISCNUMBER" | "DISC" | "DISK" | "TPOS" => {
            let (number, total_value) = split_pair(value);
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
            let parsed = value.trim().parse::<u64>().ok();
            match parsed {
                Some(total) => vec![StandardTag::DiscTotal(total)],
                None => Vec::new(),
            }
        }
        "DATE" | "TDRC" => vec![StandardTag::RecordingDate(text())],
        "TDRL" => vec![StandardTag::ReleaseTime(text())],
        "YEAR" | "TYER" => {
            let parsed = value.trim().parse::<u16>().ok();
            match parsed {
                Some(year) => vec![StandardTag::RecordingYear(year)],
                None => Vec::new(),
            }
        }
        "GENRE" | "TCON" => vec![StandardTag::Genre(text())],
        "COMMENT" => vec![StandardTag::Comment(text())],
        "COMPOSER" | "TCOM" => vec![StandardTag::Composer(text())],
        "ENCODER" | "TSSE" => vec![StandardTag::Encoder(text())],
        "ENCODER_SETTINGS" | "ENCODING" => vec![StandardTag::EncoderSettings(text())],
        "ENCODEDBY" | "ENCODED_BY" | "TENC" => vec![StandardTag::EncodedBy(text())],
        "COPYRIGHT" | "TCOP" => vec![StandardTag::Copyright(text())],
        "LABEL" | "PUBLISHER" | "ORGANIZATION" | "TPUB" => {
            vec![StandardTag::Label(text())]
        }
        "LYRICIST" | "TEXT" => vec![StandardTag::Lyricist(text())],
        "LYRICS" | "UNSYNCEDLYRICS" => vec![StandardTag::Lyrics(text())],
        "TIT1" => vec![StandardTag::Grouping(text())],
        "TFLT" | "TMED" | "MEDIA" => vec![StandardTag::MediaFormat(text())],
        "TDOR" => vec![StandardTag::OriginalReleaseDate(text())],
        "TSRC" | "ISRC" => vec![StandardTag::IdentIsrc(text())],
        "ACOUSTID_FINGERPRINT" | "ACOUSTIDFINGERPRINT" => {
            vec![StandardTag::AcoustIdFingerprint(text())]
        }
        "ACOUSTID_ID" | "ACOUSTIDID" | "ACOUSTID" => {
            vec![StandardTag::AcoustIdId(text())]
        }
        "PURL" | "URL" => vec![StandardTag::Url(text())],
        "SYNOPSIS" => vec![StandardTag::Synopsis(text())],
        "TPE3" => vec![StandardTag::Conductor(text())],
        "TPE4" => vec![StandardTag::Remixer(text())],
        "TLAN" => vec![StandardTag::Language(text())],
        "TMOO" => vec![StandardTag::Mood(text())],
        "TSOA" => vec![StandardTag::SortAlbum(text())],
        "TSOP" => vec![StandardTag::SortArtist(text())],
        "TSOT" => vec![StandardTag::SortTrackTitle(text())],
        _ => crate::tag_dictionary::lookup(&normalized, value)
            .into_iter()
            .collect(),
    };
}

//! Gives well-known raw tag names the standard meaning Symphonia did not assign.

/// Import the standard tag type from symphonia.
use symphonia::core::meta::StandardTag;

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

/// Turns a number tag or an m-of-n pair into its standard number tags.
fn pair_or_number_standards(
    text: &str,
    track: bool,
) -> Vec<StandardTag> {
    let (number, total_value) = split_pair(text);
    let mut tags = Vec::new();
    if let Ok(parsed) = number.parse::<u64>() {
        tags.push(if track {
            StandardTag::TrackNumber(parsed)
        } else {
            StandardTag::DiscNumber(parsed)
        });
    }
    if let Some(total_text) = total_value
        && let Ok(parsed) = total_text.parse::<u64>()
    {
        tags.push(if track {
            StandardTag::TrackTotal(parsed)
        } else {
            StandardTag::DiscTotal(parsed)
        });
    }
    return tags;
}

/// Turns a total tag into its standard number tag.
fn number_standard(
    text: &str,
    track: bool,
) -> Vec<StandardTag> {
    let Ok(parsed) = text.trim().parse::<u64>() else {
        return Vec::new();
    };
    if track {
        return vec![StandardTag::TrackTotal(parsed)];
    }
    return vec![StandardTag::DiscTotal(parsed)];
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
        "SUBTITLE" => vec![StandardTag::TrackSubtitle(text.into())],
        "VERSION" => vec![StandardTag::Version(text.into())],
        "ARTIST" | "TPE1" => vec![StandardTag::Artist(text.into())],
        "ALBUM" | "TALB" => vec![StandardTag::Album(text.into())],
        "ALBUMARTIST" | "ALBUM_ARTIST" | "TPE2" => vec![StandardTag::AlbumArtist(text.into())],
        "TRACKNUMBER" | "TRACK" | "TRCK" => pair_or_number_standards(&text, true),
        "TRACKTOTAL" | "TOTALTRACKS" => number_standard(&text, true),
        "DISCNUMBER" | "DISC" | "DISK" | "TPOS" => pair_or_number_standards(&text, false),
        "DISCTOTAL" | "TOTALDISCS" => number_standard(&text, false),
        "DATE" | "TDRC" => vec![StandardTag::RecordingDate(text.into())],
        "YEAR" | "TYER" => {
            let parsed = text.trim().parse::<u16>().ok();
            match parsed {
                Some(year) => vec![StandardTag::RecordingYear(year)],
                None => Vec::new(),
            }
        }
        "GENRE" | "TCON" => vec![StandardTag::Genre(text.into())],
        "ENCODER" | "TSSE" => vec![StandardTag::Encoder(text.into())],
        "ENCODER_SETTINGS" | "ENCODING" => vec![StandardTag::EncoderSettings(text.into())],
        "ENCODEDBY" | "ENCODED_BY" | "TENC" => vec![StandardTag::EncodedBy(text.into())],
        "COMPOSER" | "TCOM" => vec![StandardTag::Composer(text.into())],
        "LYRICIST" | "TEXT" => vec![StandardTag::Lyricist(text.into())],
        "WRITER" | "AUTHOR" => vec![StandardTag::Writer(text.into())],
        "ARRANGER" => vec![StandardTag::Arranger(text.into())],
        "CONDUCTOR" | "TPE3" => vec![StandardTag::Conductor(text.into())],
        "ENSEMBLE" => vec![StandardTag::Ensemble(text.into())],
        "SOLOIST" => vec![StandardTag::Soloist(text.into())],
        "PERFORMER" => vec![StandardTag::Performer(text.into())],
        "REMIXER" | "TPE4" => vec![StandardTag::Remixer(text.into())],
        "PRODUCER" => vec![StandardTag::Producer(text.into())],
        "ENGINEER" => vec![StandardTag::Engineer(text.into())],
        "COMMENT" => vec![StandardTag::Comment(text.into())],
        "DESCRIPTION" => vec![StandardTag::Description(text.into())],
        "LYRICS" | "UNSYNCEDLYRICS" => vec![StandardTag::Lyrics(text.into())],
        "COPYRIGHT" | "TCOP" => vec![StandardTag::Copyright(text.into())],
        "LICENSE" => vec![StandardTag::License(text.into())],
        "LANGUAGE" | "TLAN" => vec![StandardTag::Language(text.into())],
        "MOOD" | "TMOO" => vec![StandardTag::Mood(text.into())],
        "LABEL" | "PUBLISHER" | "ORGANIZATION" | "TPUB" => {
            vec![StandardTag::Label(text.into())]
        }
        "MEDIA" | "TFLT" | "TMED" => vec![StandardTag::MediaFormat(text.into())],
        "GROUPING" | "TIT1" => vec![StandardTag::Grouping(text.into())],
        "CATALOG" | "CATALOGNUMBER" | "CATALOG#" => {
            vec![StandardTag::IdentCatalogNumber(text.into())]
        }
        "BARCODE" => vec![StandardTag::IdentBarcode(text.into())],
        "WORK" => vec![StandardTag::Work(text.into())],
        "TDOR" | "ORIGINALDATE" => vec![StandardTag::OriginalReleaseDate(text.into())],
        "ORIGINALYEAR" => {
            let parsed = text.trim().parse::<u16>().ok();
            match parsed {
                Some(year) => vec![StandardTag::OriginalReleaseYear(year)],
                None => Vec::new(),
            }
        }
        "ORIGINALARTIST" => vec![StandardTag::OriginalArtist(text.into())],
        "ORIGINALALBUM" => vec![StandardTag::OriginalAlbum(text.into())],
        "ALBUMSORT" | "TSOA" => vec![StandardTag::SortAlbum(text.into())],
        "ALBUMARTISTSORT" => vec![StandardTag::SortAlbumArtist(text.into())],
        "ARTISTSORT" | "TSOP" => vec![StandardTag::SortArtist(text.into())],
        "TITLESORT" | "TSOT" => vec![StandardTag::SortTrackTitle(text.into())],
        "TSRC" | "ISRC" => vec![StandardTag::IdentIsrc(text.into())],
        "ACOUSTID_FINGERPRINT" | "ACOUSTIDFINGERPRINT" => {
            vec![StandardTag::AcoustIdFingerprint(text.into())]
        }
        "ACOUSTID_ID" | "ACOUSTIDID" | "ACOUSTID" => {
            vec![StandardTag::AcoustIdId(text.into())]
        }
        "PURL" | "URL" => vec![StandardTag::Url(text.into())],
        "SYNOPSIS" => vec![StandardTag::Synopsis(text.into())],
        "MUSICBRAINZ_ALBUMARTISTID" => {
            vec![StandardTag::MusicBrainzAlbumArtistId(text.into())]
        }
        "MUSICBRAINZ_ALBUMID" => vec![StandardTag::MusicBrainzAlbumId(text.into())],
        "MUSICBRAINZ_ARTISTID" => vec![StandardTag::MusicBrainzArtistId(text.into())],
        "MUSICBRAINZ_RECORDINGID" => {
            vec![StandardTag::MusicBrainzRecordingId(text.into())]
        }
        "MUSICBRAINZ_RELEASEGROUPID" => {
            vec![StandardTag::MusicBrainzReleaseGroupId(text.into())]
        }
        "MUSICBRAINZ_RELEASETRACKID" => {
            vec![StandardTag::MusicBrainzReleaseTrackId(text.into())]
        }
        "MUSICBRAINZ_TRACKID" => vec![StandardTag::MusicBrainzTrackId(text.into())],
        "MUSICBRAINZ_WORKID" => vec![StandardTag::MusicBrainzWorkId(text.into())],
        "RELEASECOUNTRY" => vec![StandardTag::ReleaseCountry(text.into())],
        "RELEASESTATUS" => vec![StandardTag::MusicBrainzReleaseStatus(text.into())],
        "RELEASETYPE" => vec![StandardTag::MusicBrainzReleaseType(text.into())],
        _ => Vec::new(),
    };
}

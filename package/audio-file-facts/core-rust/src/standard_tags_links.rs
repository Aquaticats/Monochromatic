//! Standard tags placed in the links part of the list.
/// Helpers shared by the standard tag tables.
use crate::standard_tag_entry::{
    Section,
    StandardEntry,
    plain,
};
/// Import the standard tag type from symphonia.
use symphonia::core::meta::StandardTag;
/// Standard tags whose home is the links part;
/// others return `None`.
pub(crate) fn standard_tag_in_links(standard: &StandardTag) -> Option<StandardEntry> {
    return match standard {
        StandardTag::AccurateRipCount(v) => {
            plain(Section::Links, "AccurateRip count", v.to_string())
        }
        StandardTag::AccurateRipCountAllOffsets(v) => plain(
            Section::Links,
            "AccurateRip count all offsets",
            v.to_string(),
        ),
        StandardTag::AccurateRipCountWithOffset(v) => plain(
            Section::Links,
            "AccurateRip count with offset",
            v.to_string(),
        ),
        StandardTag::AccurateRipCrc(v) => plain(Section::Links, "AccurateRip CRC", v.to_string()),
        StandardTag::AccurateRipDiscId(v) => {
            plain(Section::Links, "AccurateRip disc ID", v.to_string())
        }
        StandardTag::AccurateRipId(v) => plain(Section::Links, "AccurateRip ID", v.to_string()),
        StandardTag::AccurateRipOffset(v) => {
            plain(Section::Links, "AccurateRip offset", v.to_string())
        }
        StandardTag::AccurateRipResult(v) => {
            plain(Section::Links, "AccurateRip result", v.to_string())
        }
        StandardTag::AccurateRipTotal(v) => {
            plain(Section::Links, "AccurateRip total", v.to_string())
        }
        StandardTag::AcoustIdFingerprint(v) => {
            plain(Section::Links, "AcoustID fingerprint", v.to_string())
        }
        StandardTag::AcoustIdId(v) => plain(Section::Links, "AcoustID", v.to_string()),
        StandardTag::CdToc(v) => plain(Section::Links, "CD table of contents", v.to_string()),
        StandardTag::CdTrackIndex(v) => plain(Section::Links, "CD track index", v.to_string()),
        StandardTag::CueToolsDbDiscConfidence(v) => {
            plain(Section::Links, "CUETools disc confidence", v.to_string())
        }
        StandardTag::CueToolsDbTrackConfidence(v) => {
            plain(Section::Links, "CUETools track confidence", v.to_string())
        }
        StandardTag::IdentAsin(v) => plain(Section::Links, "ASIN", v.to_string()),
        StandardTag::IdentBarcode(v) => plain(Section::Links, "Barcode", v.to_string()),
        StandardTag::IdentEanUpn(v) => plain(Section::Links, "EAN or UPC", v.to_string()),
        StandardTag::IdentIsbn(v) => plain(Section::Links, "ISBN", v.to_string()),
        StandardTag::IdentIsrc(v) => plain(Section::Links, "ISRC", v.to_string()),
        StandardTag::IdentLccn(v) => plain(Section::Links, "LCCN", v.to_string()),
        StandardTag::IdentPn(v) => plain(Section::Links, "PN", v.to_string()),
        StandardTag::IdentPodcast(v) => plain(Section::Links, "Podcast ID", v.to_string()),
        StandardTag::IdentUpc(v) => plain(Section::Links, "UPC", v.to_string()),
        StandardTag::ImdbTitleId(v) => plain(Section::Links, "IMDb title ID", v.to_string()),
        StandardTag::InternetRadioName(v) => plain(Section::Links, "Internet radio", v.to_string()),
        StandardTag::InternetRadioOwner(v) => {
            plain(Section::Links, "Internet radio owner", v.to_string())
        }
        StandardTag::MusicBrainzAlbumArtistId(v) => {
            plain(Section::Links, "MusicBrainz album artist", v.to_string())
        }
        StandardTag::MusicBrainzAlbumId(v) => {
            plain(Section::Links, "MusicBrainz album", v.to_string())
        }
        StandardTag::MusicBrainzArtistId(v) => {
            plain(Section::Links, "MusicBrainz artist", v.to_string())
        }
        StandardTag::MusicBrainzDiscId(v) => {
            plain(Section::Links, "MusicBrainz disc", v.to_string())
        }
        StandardTag::MusicBrainzGenreId(v) => {
            plain(Section::Links, "MusicBrainz genre", v.to_string())
        }
        StandardTag::MusicBrainzLabelId(v) => {
            plain(Section::Links, "MusicBrainz label", v.to_string())
        }
        StandardTag::MusicBrainzOriginalAlbumId(v) => {
            plain(Section::Links, "MusicBrainz original album", v.to_string())
        }
        StandardTag::MusicBrainzOriginalArtistId(v) => {
            plain(Section::Links, "MusicBrainz original artist", v.to_string())
        }
        StandardTag::MusicBrainzRecordingId(v) => {
            plain(Section::Links, "MusicBrainz recording", v.to_string())
        }
        StandardTag::MusicBrainzReleaseGroupId(v) => {
            plain(Section::Links, "MusicBrainz release group", v.to_string())
        }
        StandardTag::MusicBrainzReleaseTrackId(v) => {
            plain(Section::Links, "MusicBrainz release track", v.to_string())
        }
        StandardTag::MusicBrainzTrackId(v) => {
            plain(Section::Links, "MusicBrainz track", v.to_string())
        }
        StandardTag::MusicBrainzTrmId(v) => plain(Section::Links, "MusicBrainz TRM", v.to_string()),
        StandardTag::MusicBrainzWorkId(v) => {
            plain(Section::Links, "MusicBrainz work", v.to_string())
        }
        StandardTag::TmdbMovieId(v) => plain(Section::Links, "TMDB movie ID", v.to_string()),
        StandardTag::TmdbSeriesId(v) => plain(Section::Links, "TMDB series ID", v.to_string()),
        StandardTag::TvdbEpisodeId(v) => plain(Section::Links, "TVDB episode ID", v.to_string()),
        StandardTag::TvdbMovieId(v) => plain(Section::Links, "TVDB movie ID", v.to_string()),
        StandardTag::TvdbSeriesId(v) => plain(Section::Links, "TVDB series ID", v.to_string()),
        StandardTag::Url(v) => plain(Section::Links, "Link", v.to_string()),
        StandardTag::UrlArtist(v) => plain(Section::Links, "Artist link", v.to_string()),
        StandardTag::UrlCopyright(v) => plain(Section::Links, "Copyright link", v.to_string()),
        StandardTag::UrlInternetRadio(v) => {
            plain(Section::Links, "Internet radio link", v.to_string())
        }
        StandardTag::UrlLabel(v) => plain(Section::Links, "Label link", v.to_string()),
        StandardTag::UrlOfficial(v) => plain(Section::Links, "Official link", v.to_string()),
        StandardTag::UrlPayment(v) => plain(Section::Links, "Payment link", v.to_string()),
        StandardTag::UrlPodcast(v) => plain(Section::Links, "Podcast link", v.to_string()),
        StandardTag::UrlPurchase(v) => plain(Section::Links, "Purchase link", v.to_string()),
        StandardTag::UrlSource(v) => plain(Section::Links, "Source link", v.to_string()),
        _ => None,
    };
}

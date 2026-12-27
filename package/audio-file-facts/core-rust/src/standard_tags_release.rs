//! Standard tags placed in the release part of the list.
/// Helpers shared by the standard tag tables.
use crate::standard_tag_entry::{
    Part,
    Section,
    StandardEntry,
    content_advisory_text,
    entry,
    plain,
    rating_text,
    yes_no,
};
/// Import the standard tag type from symphonia.
use symphonia::core::meta::StandardTag;
/// Standard tags whose home is the release part;
/// others return `None`.
pub(crate) fn standard_tag_in_release(standard: &StandardTag) -> Option<StandardEntry> {
    return match standard {
        StandardTag::Bpm(v) => plain(Section::Release, "Tempo", format!("{v} BPM")),
        StandardTag::CollectionTitle(v) => plain(Section::Release, "Collection", v.to_string()),
        StandardTag::CompilationFlag(v) => Some(entry(
            Section::Release,
            "Compilation",
            yes_no(*v),
            false,
            Part::Plain,
        )),
        StandardTag::ContentAdvisory(v) => Some(entry(
            Section::Release,
            "Content advisory",
            content_advisory_text(v),
            false,
            Part::Plain,
        )),
        StandardTag::ContentRating(v) => plain(Section::Release, "Content rating", v.to_string()),
        StandardTag::ContentType(v) => plain(Section::Release, "Type", v.to_string()),
        StandardTag::Copyright(v) => plain(Section::Release, "Copyright", v.to_string()),
        StandardTag::DigitizedDate(v) => plain(Section::Release, "Digitized date", v.to_string()),
        StandardTag::DiscSubtitle(v) => plain(Section::Release, "Disc subtitle", v.to_string()),
        StandardTag::EditionTitle(v) => plain(Section::Release, "Edition", v.to_string()),
        StandardTag::EncodingDate(v) => plain(Section::File, "Encoding date", v.to_string()),
        StandardTag::Grouping(v) => plain(Section::Release, "Grouping", v.to_string()),
        StandardTag::IdentCatalogNumber(v) => {
            plain(Section::Release, "Catalog number", v.to_string())
        }
        StandardTag::InitialKey(v) => plain(Section::Release, "Key", v.to_string()),
        StandardTag::Keywords(v) => plain(Section::Release, "Keywords", v.to_string()),
        StandardTag::Label(v) => plain(Section::Release, "Label", v.to_string()),
        StandardTag::LabelCode(v) => plain(Section::Release, "Label code", v.to_string()),
        StandardTag::Language(v) => plain(Section::Release, "Language", v.to_string()),
        StandardTag::License(v) => plain(Section::Release, "License", v.to_string()),
        StandardTag::Measure(v) => plain(Section::Release, "Measure", v.to_string()),
        StandardTag::MediaFormat(v) => plain(Section::Release, "Medium", v.to_string()),
        StandardTag::Mood(v) => plain(Section::Release, "Mood", v.to_string()),
        StandardTag::MovementName(v) => plain(Section::Release, "Movement name", v.to_string()),
        StandardTag::MovementNumber(v) => Some(entry(
            Section::Release,
            "Movement",
            v.to_string(),
            false,
            Part::MovementNumber,
        )),
        StandardTag::MovementTotal(v) => Some(entry(
            Section::Release,
            "Movement",
            v.to_string(),
            false,
            Part::MovementTotal,
        )),
        StandardTag::MovieTitle(v) => plain(Section::Release, "Movie", v.to_string()),
        StandardTag::MusicBrainzReleaseStatus(v) => {
            plain(Section::Release, "Release status", v.to_string())
        }
        StandardTag::MusicBrainzReleaseType(v) => plain(Section::Release, "Type", v.to_string()),
        StandardTag::Opus(v) => plain(Section::Release, "Opus", v.to_string()),
        StandardTag::OpusNumber(v) => plain(Section::Release, "Opus number", v.to_string()),
        StandardTag::OriginalAlbum(v) => plain(Section::Release, "Original album", v.to_string()),
        StandardTag::OriginalArtist(v) => plain(Section::Release, "Original artist", v.to_string()),
        StandardTag::OriginalFile(v) => plain(Section::Release, "Original file", v.to_string()),
        StandardTag::OriginalRecordingDate(v) => Some(entry(
            Section::Release,
            "Original date",
            v.to_string(),
            false,
            Part::OriginalDate {
                rank: 3,
            },
        )),
        StandardTag::OriginalRecordingTime(v) => Some(entry(
            Section::Release,
            "Original date",
            v.to_string(),
            false,
            Part::OriginalDate {
                rank: 4,
            },
        )),
        StandardTag::OriginalRecordingYear(v) => Some(entry(
            Section::Release,
            "Original date",
            v.to_string(),
            false,
            Part::OriginalDate {
                rank: 1,
            },
        )),
        StandardTag::OriginalReleaseDate(v) => Some(entry(
            Section::Release,
            "Original date",
            v.to_string(),
            false,
            Part::OriginalDate {
                rank: 5,
            },
        )),
        StandardTag::OriginalReleaseTime(v) => Some(entry(
            Section::Release,
            "Original date",
            v.to_string(),
            false,
            Part::OriginalDate {
                rank: 6,
            },
        )),
        StandardTag::OriginalReleaseYear(v) => Some(entry(
            Section::Release,
            "Original date",
            v.to_string(),
            false,
            Part::OriginalDate {
                rank: 2,
            },
        )),
        StandardTag::Owner(v) => plain(Section::Release, "Owner", v.to_string()),
        StandardTag::Part(v) => plain(Section::Release, "Part", v.to_string()),
        StandardTag::PartNumber(v) => Some(entry(
            Section::Release,
            "Part",
            v.to_string(),
            false,
            Part::PieceNumber,
        )),
        StandardTag::PartTitle(v) => plain(Section::Release, "Part title", v.to_string()),
        StandardTag::PartTotal(v) => Some(entry(
            Section::Release,
            "Part",
            v.to_string(),
            false,
            Part::PieceTotal,
        )),
        StandardTag::Period(v) => plain(Section::Release, "Period", v.to_string()),
        StandardTag::PlayCounter(v) => plain(Section::Release, "Play count", v.to_string()),
        StandardTag::PodcastCategory(v) => {
            plain(Section::Release, "Podcast category", v.to_string())
        }
        StandardTag::PodcastFlag(v) => Some(entry(
            Section::Release,
            "Podcast",
            yes_no(*v),
            false,
            Part::Plain,
        )),
        StandardTag::PodcastKeywords(v) => {
            plain(Section::Release, "Podcast keywords", v.to_string())
        }
        StandardTag::ProductionCopyright(v) => {
            plain(Section::Release, "Production copyright", v.to_string())
        }
        StandardTag::PurchaseDate(v) => plain(Section::Release, "Purchase date", v.to_string()),
        StandardTag::Rating(v) => plain(Section::Release, "Rating", rating_text(*v)),
        StandardTag::RecordingLocation(v) => {
            plain(Section::Release, "Recording location", v.to_string())
        }
        StandardTag::ReleaseCountry(v) => plain(Section::Release, "Country", v.to_string()),
        StandardTag::SortAlbum(v) => plain(Section::Other, "Sort album", v.to_string()),
        StandardTag::SortAlbumArtist(v) => {
            plain(Section::Other, "Sort album artist", v.to_string())
        }
        StandardTag::SortArtist(v) => plain(Section::Other, "Sort artist", v.to_string()),
        StandardTag::SortCollectionTitle(v) => {
            plain(Section::Other, "Sort collection", v.to_string())
        }
        StandardTag::SortComposer(v) => plain(Section::Other, "Sort composer", v.to_string()),
        StandardTag::SortEditionTitle(v) => plain(Section::Other, "Sort edition", v.to_string()),
        StandardTag::SortMovieTitle(v) => plain(Section::Other, "Sort movie", v.to_string()),
        StandardTag::SortOpusTitle(v) => plain(Section::Other, "Sort opus", v.to_string()),
        StandardTag::SortPartTitle(v) => plain(Section::Other, "Sort part", v.to_string()),
        StandardTag::SortTrackTitle(v) => plain(Section::Other, "Sort title", v.to_string()),
        StandardTag::SortTvEpisodeTitle(v) => {
            plain(Section::Other, "Sort TV episode", v.to_string())
        }
        StandardTag::SortTvSeasonTitle(v) => plain(Section::Other, "Sort TV season", v.to_string()),
        StandardTag::SortTvSeriesTitle(v) => plain(Section::Other, "Sort TV series", v.to_string()),
        StandardTag::SortVolumeTitle(v) => plain(Section::Other, "Sort volume", v.to_string()),
        StandardTag::Subject(v) => plain(Section::Release, "Subject", v.to_string()),
        StandardTag::TaggingDate(v) => plain(Section::File, "Tagging date", v.to_string()),
        StandardTag::TermsOfUse(v) => plain(Section::Release, "Terms of use", v.to_string()),
        StandardTag::Tuning(v) => plain(Section::Release, "Tuning", v.to_string()),
        StandardTag::TvEpisodeNumber(v) => Some(entry(
            Section::Release,
            "TV episode",
            v.to_string(),
            false,
            Part::EpisodeNumber,
        )),
        StandardTag::TvEpisodeTitle(v) => plain(Section::Release, "TV episode", v.to_string()),
        StandardTag::TvEpisodeTotal(v) => Some(entry(
            Section::Release,
            "TV episode",
            v.to_string(),
            false,
            Part::EpisodeTotal,
        )),
        StandardTag::TvNetwork(v) => plain(Section::Release, "TV network", v.to_string()),
        StandardTag::TvSeasonNumber(v) => Some(entry(
            Section::Release,
            "TV season",
            v.to_string(),
            false,
            Part::SeasonNumber,
        )),
        StandardTag::TvSeasonTitle(v) => plain(Section::Release, "TV season", v.to_string()),
        StandardTag::TvSeasonTotal(v) => Some(entry(
            Section::Release,
            "TV season",
            v.to_string(),
            false,
            Part::SeasonTotal,
        )),
        StandardTag::TvSeriesTitle(v) => plain(Section::Release, "TV series", v.to_string()),
        StandardTag::VolumeNumber(v) => Some(entry(
            Section::Release,
            "Volume",
            v.to_string(),
            false,
            Part::VolumeNumber,
        )),
        StandardTag::VolumeTitle(v) => plain(Section::Release, "Volume title", v.to_string()),
        StandardTag::VolumeTotal(v) => Some(entry(
            Section::Release,
            "Volume",
            v.to_string(),
            false,
            Part::VolumeTotal,
        )),
        StandardTag::Work(v) => plain(Section::Release, "Work", v.to_string()),
        StandardTag::WrittenDate(v) => plain(Section::Release, "Written date", v.to_string()),
        _ => None,
    };
}

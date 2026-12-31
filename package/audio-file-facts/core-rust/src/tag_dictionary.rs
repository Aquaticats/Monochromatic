// SPDX-License-Identifier: MPL-2.0
// Adapted from Symphonia (the previous player fork).
// Copyright (c) 2019-2026 The Project Symphonia Developers.
//
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Tag names across Vorbis comments,
//! APE,
//! RIFF INFO,
//! ID3 and iTunes.
//! Adapted from the maps in symphonia-metadata,
//! with canonical names for
//! the player's own container readers.
//! Pair parsing precedes this lookup.

use crate::tag_values::{
    ContentAdvisory,
    StandardTag,
};

/// What:
/// Decode the native type of a standardized text field.
/// Why:
/// Unknown keys and non-numeric values must survive as ordinary text,
/// without manufacturing a valid numeric tag.
/// In TypeScript,
/// `return schema[key]?.parse(value)`.
pub(crate) fn lookup(
    key: &str,
    value: &str,
) -> Option<StandardTag> {
    return Some(match key {
        "ACCURATERIPCOUNT" | "ACCURATE_RIP_COUNT" => {
            StandardTag::AccurateRipCount(value.to_owned().into())
        }
        "ACCURATERIPCOUNTALLOFFSETS" | "ACCURATE_RIP_COUNT_ALL_OFFSETS" => {
            StandardTag::AccurateRipCountAllOffsets(value.to_owned().into())
        }
        "ACCURATERIPCOUNTWITHOFFSET" | "ACCURATE_RIP_COUNT_WITH_OFFSET" => {
            StandardTag::AccurateRipCountWithOffset(value.to_owned().into())
        }
        "ACCURATERIPCRC" | "ACCURATE_RIP_CRC" => {
            StandardTag::AccurateRipCrc(value.to_owned().into())
        }
        "ACCURATERIPDISCID" | "ACCURATE_RIP_DISC_ID" => {
            StandardTag::AccurateRipDiscId(value.to_owned().into())
        }
        "ACCURATERIPID" | "ACCURATE_RIP_ID" => StandardTag::AccurateRipId(value.to_owned().into()),
        "ACCURATERIPOFFSET" | "ACCURATE_RIP_OFFSET" => {
            StandardTag::AccurateRipOffset(value.to_owned().into())
        }
        "ACCURATERIPRESULT" | "ACCURATE_RIP_RESULT" => {
            StandardTag::AccurateRipResult(value.to_owned().into())
        }
        "ACCURATERIPTOTAL" | "ACCURATE_RIP_TOTAL" => {
            StandardTag::AccurateRipTotal(value.to_owned().into())
        }
        "ACOUSTIDFINGERPRINT"
        | "ACOUSTID_FINGERPRINT"
        | "ACOUST_ID_FINGERPRINT"
        | "COM.APPLE.ITUNES:ACOUSTID_FINGERPRINT" => {
            StandardTag::AcoustIdFingerprint(value.to_owned().into())
        }
        "ACOUSTIDID" | "ACOUSTID_ID" | "ACOUST_ID_ID" | "COM.APPLE.ITUNES:ACOUSTID_ID" => {
            StandardTag::AcoustIdId(value.to_owned().into())
        }
        "ACTOR" => StandardTag::Actor(value.to_owned().into()),
        "ALBUM" | "IPRD" | "TALB" | "©ALB" => StandardTag::Album(value.to_owned().into()),
        "AART" | "ALBUMARTIST" | "ALBUM_ARTIST" | "TPE2" => {
            StandardTag::AlbumArtist(value.to_owned().into())
        }
        "ARRANGER" => StandardTag::Arranger(value.to_owned().into()),
        "ARTDIRECTOR" | "ART_DIRECTOR" => StandardTag::ArtDirector(value.to_owned().into()),
        "ARTIST" | "COM.APPLE.ITUNES:ARTISTS" | "IART" | "TPE1" | "©ART" => {
            StandardTag::Artist(value.to_owned().into())
        }
        "ASSISTANTDIRECTOR" | "ASSISTANT_DIRECTOR" => {
            StandardTag::AssistantDirector(value.to_owned().into())
        }
        "BPM" | "TBPM" | "TMPO" => StandardTag::Bpm(value.trim().parse().ok()?),
        "CDTOC" | "CD_TOC" | "COM.APPLE.ITUNES:ITUNES_CDDB_1" | "ITOC" => {
            StandardTag::CdToc(value.to_owned().into())
        }
        "CDTRACKINDEX" | "CD_TRACK_INDEX" => StandardTag::CdTrackIndex(value.trim().parse().ok()?),
        "CHAPTERTITLE" | "CHAPTER_TITLE" => StandardTag::ChapterTitle(value.to_owned().into()),
        "CHOREGRAPHER" => StandardTag::Choregrapher(value.to_owned().into()),
        "CINEMATOGRAPHER" => StandardTag::Cinematographer(value.to_owned().into()),
        "COLLECTIONTITLE" | "COLLECTION_TITLE" => {
            StandardTag::CollectionTitle(value.to_owned().into())
        }
        "CMNT" | "COMM" | "COMMENT" | "ICMT" | "©CMT" => {
            StandardTag::Comment(value.to_owned().into())
        }
        "COMPILATION" | "COMPILATIONFLAG" | "COMPILATION_FLAG" | "CPIL" | "TCMP" => {
            StandardTag::CompilationFlag(match value.trim() {
                "true" | "yes" | "1" | "True" => true,
                "false" | "no" | "0" | "False" => false,
                _ => return None,
            })
        }
        "COMPOSER" | "IMUS" | "TCOM" | "©WRT" => StandardTag::Composer(value.to_owned().into()),
        "COM.APPLE.ITUNES:CONDUCTOR" | "CONDUCTOR" | "TPE3" => {
            StandardTag::Conductor(value.to_owned().into())
        }
        "CONTENTADVISORY" | "CONTENT_ADVISORY" | "RTNG" => {
            StandardTag::ContentAdvisory(match value.trim() {
                "0" => ContentAdvisory::None,
                "1" | "4" => ContentAdvisory::Explicit,
                "2" => ContentAdvisory::Censored,
                _ => return None,
            })
        }
        "CONTENTRATING" | "CONTENT_RATING" => StandardTag::ContentRating(value.to_owned().into()),
        "CONTENTTYPE" | "CONTENT_TYPE" => StandardTag::ContentType(value.to_owned().into()),
        "COPRODUCER" => StandardTag::Coproducer(value.to_owned().into()),
        "COPYRIGHT" | "CPRT" | "ICOP" | "TCOP" | "©CPY" => {
            StandardTag::Copyright(value.to_owned().into())
        }
        "COSTUMEDESIGNER" | "COSTUME_DESIGNER" => {
            StandardTag::CostumeDesigner(value.to_owned().into())
        }
        "CTDBDISCCONFIDENCE" | "CUETOOLSDBDISCCONFIDENCE" | "CUE_TOOLS_DB_DISC_CONFIDENCE" => {
            StandardTag::CueToolsDbDiscConfidence(value.to_owned().into())
        }
        "CTDBTRACKCONFIDENCE" | "CUETOOLSDBTRACKCONFIDENCE" | "CUE_TOOLS_DB_TRACK_CONFIDENCE" => {
            StandardTag::CueToolsDbTrackConfidence(value.to_owned().into())
        }
        "DESC" | "DESCRIPTION" | "©DES" => StandardTag::Description(value.to_owned().into()),
        "DIGITIZEDDATE" | "DIGITIZED_DATE" => StandardTag::DigitizedDate(value.to_owned().into()),
        "DIRECTOR" => StandardTag::Director(value.to_owned().into()),
        "DISC" | "DISCNUMBER" | "DISC_NUMBER" | "DISK" | "DISKNUMBER" | "TPOS" => {
            StandardTag::DiscNumber(value.trim().parse().ok()?)
        }
        "COM.APPLE.ITUNES:DISCSUBTITLE"
        | "DISCSUBTITLE"
        | "DISC_SUBTITLE"
        | "DISKSUBTITLE"
        | "TSST" => StandardTag::DiscSubtitle(value.to_owned().into()),
        "DISCTOTAL" | "DISC_TOTAL" | "DISKTOTAL" | "TOTALDISCS" => {
            StandardTag::DiscTotal(value.trim().parse().ok()?)
        }
        "DISTRIBUTOR" => StandardTag::Distributor(value.to_owned().into()),
        "EDITEDBY" | "EDITED_BY" => StandardTag::EditedBy(value.to_owned().into()),
        "EDITIONTITLE" | "EDITION_TITLE" => StandardTag::EditionTitle(value.to_owned().into()),
        "ENCODEDBY" | "ENCODED_BY" | "IENC" | "ITCH" | "TENC" => {
            StandardTag::EncodedBy(value.to_owned().into())
        }
        "ENCODER" | "ISFT" | "TSSE" | "©TOO" => StandardTag::Encoder(value.to_owned().into()),
        "ENCODERSETTINGS" | "ENCODER_SETTINGS" | "ENCODING" => {
            StandardTag::EncoderSettings(value.to_owned().into())
        }
        "ENCODINGDATE" | "ENCODING_DATE" | "TDEN" => {
            StandardTag::EncodingDate(value.to_owned().into())
        }
        "COM.APPLE.ITUNES:ENGINEER" | "ENGINEER" | "IENG" => {
            StandardTag::Engineer(value.to_owned().into())
        }
        "ENSEMBLE" => StandardTag::Ensemble(value.to_owned().into()),
        "EXECUTIVEPRODUCER" | "EXECUTIVE_PRODUCER" => {
            StandardTag::ExecutiveProducer(value.to_owned().into())
        }
        "GENR" | "GENRE" | "IGNR" | "ISGN" | "TCON" | "©GEN" => {
            StandardTag::Genre(value.to_owned().into())
        }
        "GROUPING" | "GRP1" | "TIT1" | "©GRP" => StandardTag::Grouping(value.to_owned().into()),
        "ASIN" | "COM.APPLE.ITUNES:ASIN" | "IDENTASIN" | "IDENT_ASIN" => {
            StandardTag::IdentAsin(value.to_owned().into())
        }
        "BARCODE" | "COM.APPLE.ITUNES:BARCODE" | "IDENTBARCODE" | "IDENT_BARCODE" => {
            StandardTag::IdentBarcode(value.to_owned().into())
        }
        "CATALOG"
        | "CATALOGNUMBER"
        | "CATALOGUE_#"
        | "CATALOG_#"
        | "COM.APPLE.ITUNES:CATALOGNUMBER"
        | "IDENTCATALOGNUMBER"
        | "IDENT_CATALOG_NUMBER"
        | "LABELNO" => StandardTag::IdentCatalogNumber(value.to_owned().into()),
        "EAN/UPC" | "EAN/UPN" | "IDENTEANUPN" | "IDENT_EAN_UPN" => {
            StandardTag::IdentEanUpn(value.to_owned().into())
        }
        "IDENTISBN" | "IDENT_ISBN" | "ISBN" => StandardTag::IdentIsbn(value.to_owned().into()),
        "COM.APPLE.ITUNES:ISRC" | "IDENTISRC" | "IDENT_ISRC" | "ISRC" | "TSRC" => {
            StandardTag::IdentIsrc(value.to_owned().into())
        }
        "IDENTLCCN" | "IDENT_LCCN" => StandardTag::IdentLccn(value.to_owned().into()),
        "IDENTPN" | "IDENT_PN" | "PRODUCTNUMBER" => StandardTag::IdentPn(value.to_owned().into()),
        "IDENTPODCAST" | "IDENT_PODCAST" | "TGID" => {
            StandardTag::IdentPodcast(value.to_owned().into())
        }
        "IDENTUPC" | "IDENT_UPC" | "UPC" => StandardTag::IdentUpc(value.to_owned().into()),
        "IMDBTITLEID" | "IMDB_TITLE_ID" => StandardTag::ImdbTitleId(value.to_owned().into()),
        "COM.APPLE.ITUNES:INITIALKEY" | "INITIALKEY" | "INITIAL_KEY" | "TKEY" => {
            StandardTag::InitialKey(value.to_owned().into())
        }
        "INTERNETRADIONAME" | "INTERNET_RADIO_NAME" | "TRSN" => {
            StandardTag::InternetRadioName(value.to_owned().into())
        }
        "INTERNETRADIOOWNER" | "INTERNET_RADIO_OWNER" | "TRSO" => {
            StandardTag::InternetRadioOwner(value.to_owned().into())
        }
        "KEYWORDS" => StandardTag::Keywords(value.to_owned().into()),
        "COM.APPLE.ITUNES:LABEL" | "LABEL" | "ORGANIZATION" | "PUBLISHER" | "TORG" | "TPUB" => {
            StandardTag::Label(value.to_owned().into())
        }
        "LABELCODE" | "LABEL_CODE" => StandardTag::LabelCode(value.to_owned().into()),
        "COM.APPLE.ITUNES:LANGUAGE" | "ILNG" | "LANG" | "LANGUAGE" | "TLAN" => {
            StandardTag::Language(value.to_owned().into())
        }
        "COM.APPLE.ITUNES:LICENSE" | "LICENSE" => StandardTag::License(value.to_owned().into()),
        "COM.APPLE.ITUNES:LYRICIST" | "LYRICIST" | "TEXT" => {
            StandardTag::Lyricist(value.to_owned().into())
        }
        "LYRICS" | "UNSYNCEDLYRICS" | "USLT" | "©LYR" => {
            StandardTag::Lyrics(value.to_owned().into())
        }
        "MEASURE" => StandardTag::Measure(value.to_owned().into()),
        "COM.APPLE.ITUNES:MEDIA"
        | "IMED"
        | "ISRF"
        | "MEDIA"
        | "MEDIAFORMAT"
        | "MEDIA_FORMAT"
        | "TMED" => StandardTag::MediaFormat(value.to_owned().into()),
        "COM.APPLE.ITUNES:DJMIXER" | "DJMIXER" | "MIXDJ" | "MIX_DJ" => {
            StandardTag::MixDj(value.to_owned().into())
        }
        "COM.APPLE.ITUNES:MIXER" | "MIXENGINEER" | "MIXER" | "MIX_ENGINEER" => {
            StandardTag::MixEngineer(value.to_owned().into())
        }
        "COM.APPLE.ITUNES:MOOD" | "MOOD" | "TMOO" => StandardTag::Mood(value.to_owned().into()),
        "MOVEMENTNAME" | "MOVEMENT_NAME" | "MVNM" => {
            StandardTag::MovementName(value.to_owned().into())
        }
        "MOVEMENTNUMBER" | "MOVEMENT_NUMBER" | "MVIN" => {
            StandardTag::MovementNumber(value.trim().parse().ok()?)
        }
        "MOVEMENT" | "MOVEMENTTOTAL" | "MOVEMENT_TOTAL" => {
            StandardTag::MovementTotal(value.trim().parse().ok()?)
        }
        "MOVIETITLE" | "MOVIE_TITLE" => StandardTag::MovieTitle(value.to_owned().into()),
        "MP3GAINALBUMMINMAX" | "MP3GAIN_ALBUM_MINMAX" | "MP3_GAIN_ALBUM_MIN_MAX" => {
            StandardTag::Mp3GainAlbumMinMax(value.to_owned().into())
        }
        "MP3GAINMINMAX" | "MP3GAIN_MINMAX" | "MP3_GAIN_MIN_MAX" => {
            StandardTag::Mp3GainMinMax(value.to_owned().into())
        }
        "MP3GAINUNDO" | "MP3GAIN_UNDO" | "MP3_GAIN_UNDO" => {
            StandardTag::Mp3GainUndo(value.to_owned().into())
        }
        "COM.APPLE.ITUNES:MUSICBRAINZ_ALBUM_ARTIST_ID"
        | "MUSICBRAINZALBUMARTISTID"
        | "MUSICBRAINZ_ALBUMARTISTID"
        | "MUSIC_BRAINZ_ALBUM_ARTIST_ID" => {
            StandardTag::MusicBrainzAlbumArtistId(value.to_owned().into())
        }
        "COM.APPLE.ITUNES:MUSICBRAINZ_ALBUM_ID"
        | "MUSICBRAINZALBUMID"
        | "MUSICBRAINZ_ALBUMID"
        | "MUSIC_BRAINZ_ALBUM_ID" => StandardTag::MusicBrainzAlbumId(value.to_owned().into()),
        "COM.APPLE.ITUNES:MUSICBRAINZ_ARTIST_ID"
        | "MUSICBRAINZARTISTID"
        | "MUSICBRAINZ_ARTISTID"
        | "MUSIC_BRAINZ_ARTIST_ID" => StandardTag::MusicBrainzArtistId(value.to_owned().into()),
        "COM.APPLE.ITUNES:MUSICBRAINZ_DISC_ID"
        | "MUSICBRAINZDISCID"
        | "MUSICBRAINZ_DISCID"
        | "MUSIC_BRAINZ_DISC_ID" => StandardTag::MusicBrainzDiscId(value.to_owned().into()),
        "MUSICBRAINZGENREID" | "MUSIC_BRAINZ_GENRE_ID" => {
            StandardTag::MusicBrainzGenreId(value.to_owned().into())
        }
        "MUSICBRAINZLABELID" | "MUSIC_BRAINZ_LABEL_ID" => {
            StandardTag::MusicBrainzLabelId(value.to_owned().into())
        }
        "COM.APPLE.ITUNES:MUSICBRAINZ_ORIGINAL_ALBUM_ID"
        | "MUSICBRAINZORIGINALALBUMID"
        | "MUSICBRAINZ_ORIGINALALBUMID"
        | "MUSIC_BRAINZ_ORIGINAL_ALBUM_ID" => {
            StandardTag::MusicBrainzOriginalAlbumId(value.to_owned().into())
        }
        "MUSICBRAINZORIGINALARTISTID"
        | "MUSICBRAINZ_ORIGINALARTISTID"
        | "MUSIC_BRAINZ_ORIGINAL_ARTIST_ID" => {
            StandardTag::MusicBrainzOriginalArtistId(value.to_owned().into())
        }
        "MUSICBRAINZRECORDINGID" | "MUSICBRAINZ_RECORDINGID" | "MUSIC_BRAINZ_RECORDING_ID" => {
            StandardTag::MusicBrainzRecordingId(value.to_owned().into())
        }
        "MUSICBRAINZRELEASEGROUPID"
        | "MUSICBRAINZ_RELEASEGROUPID"
        | "MUSIC_BRAINZ_RELEASE_GROUP_ID" => {
            StandardTag::MusicBrainzReleaseGroupId(value.to_owned().into())
        }
        "COM.APPLE.ITUNES:MUSICBRAINZ_ALBUM_STATUS"
        | "MUSICBRAINZRELEASESTATUS"
        | "MUSICBRAINZ_ALBUMSTATUS"
        | "MUSIC_BRAINZ_RELEASE_STATUS"
        | "RELEASESTATUS" => StandardTag::MusicBrainzReleaseStatus(value.to_owned().into()),
        "MUSICBRAINZRELEASETRACKID"
        | "MUSICBRAINZ_RELEASETRACKID"
        | "MUSIC_BRAINZ_RELEASE_TRACK_ID" => {
            StandardTag::MusicBrainzReleaseTrackId(value.to_owned().into())
        }
        "COM.APPLE.ITUNES:MUSICBRAINZ_ALBUM_TYPE"
        | "MUSICBRAINZRELEASETYPE"
        | "MUSICBRAINZ_ALBUMTYPE"
        | "MUSIC_BRAINZ_RELEASE_TYPE"
        | "RELEASETYPE" => StandardTag::MusicBrainzReleaseType(value.to_owned().into()),
        "COM.APPLE.ITUNES:MUSICBRAINZ_TRACK_ID"
        | "MUSICBRAINZTRACKID"
        | "MUSICBRAINZ_TRACKID"
        | "MUSIC_BRAINZ_TRACK_ID" => StandardTag::MusicBrainzTrackId(value.to_owned().into()),
        "COM.APPLE.ITUNES:MUSICBRAINZ_TRM_ID"
        | "MUSICBRAINZTRMID"
        | "MUSICBRAINZ_TRMID"
        | "MUSIC_BRAINZ_TRM_ID" => StandardTag::MusicBrainzTrmId(value.to_owned().into()),
        "COM.APPLE.ITUNES:MUSICBRAINZ_WORK_ID"
        | "MUSICBRAINZWORKID"
        | "MUSICBRAINZ_WORKID"
        | "MUSIC_BRAINZ_WORK_ID" => StandardTag::MusicBrainzWorkId(value.to_owned().into()),
        "NARRATOR" => StandardTag::Narrator(value.to_owned().into()),
        "OPUS" => StandardTag::Opus(value.to_owned().into()),
        "OPUSNUMBER" | "OPUS_NUMBER" => StandardTag::OpusNumber(value.trim().parse().ok()?),
        "ORIGINALALBUM" | "ORIGINAL_ALBUM" | "TOAL" => {
            StandardTag::OriginalAlbum(value.to_owned().into())
        }
        "ORIGINALARTIST" | "ORIGINAL_ARTIST" | "TOPE" => {
            StandardTag::OriginalArtist(value.to_owned().into())
        }
        "FILE" | "ORIGINALFILE" | "ORIGINAL_FILE" | "TOFN" => {
            StandardTag::OriginalFile(value.to_owned().into())
        }
        "ORIGINALLYRICIST" | "ORIGINAL_LYRICIST" | "TOLY" => {
            StandardTag::OriginalLyricist(value.to_owned().into())
        }
        "ORIGINALRECORDINGDATE" | "ORIGINAL_RECORDING_DATE" => {
            StandardTag::OriginalRecordingDate(value.to_owned().into())
        }
        "ORIGINALRECORDINGTIME" | "ORIGINAL_RECORDING_TIME" => {
            StandardTag::OriginalRecordingTime(value.to_owned().into())
        }
        "ORIGINALRECORDINGYEAR" | "ORIGINAL_RECORDING_YEAR" => {
            StandardTag::OriginalRecordingYear(value.trim().parse().ok()?)
        }
        "COM.APPLE.ITUNES:ORIGINALDATE"
        | "ORIGINALDATE"
        | "ORIGINALRELEASEDATE"
        | "ORIGINAL_RELEASE_DATE"
        | "TDOR" => StandardTag::OriginalReleaseDate(value.to_owned().into()),
        "ORIGINALRELEASETIME" | "ORIGINAL_RELEASE_TIME" => {
            StandardTag::OriginalReleaseTime(value.to_owned().into())
        }
        "ORIGINALRELEASEYEAR" | "ORIGINALYEAR" | "ORIGINAL_RELEASE_YEAR" | "TORY" => {
            StandardTag::OriginalReleaseYear(value.trim().parse().ok()?)
        }
        "ORIGINALWRITER" | "ORIGINAL_WRITER" => {
            StandardTag::OriginalWriter(value.to_owned().into())
        }
        "OWNER" | "TOWN" => StandardTag::Owner(value.to_owned().into()),
        "PART" => StandardTag::Part(value.to_owned().into()),
        "PARTNUMBER" | "PART_NUMBER" | "PRT1" => {
            StandardTag::PartNumber(value.trim().parse().ok()?)
        }
        "PARTTITLE" | "PART_TITLE" => StandardTag::PartTitle(value.to_owned().into()),
        "PARTTOTAL" | "PART_TOTAL" | "PRT2" => StandardTag::PartTotal(value.trim().parse().ok()?),
        "PERFORMER" => StandardTag::Performer(value.to_owned().into()),
        "PERIOD" => StandardTag::Period(value.to_owned().into()),
        "PLAYCOUNTER" | "PLAY_COUNTER" => StandardTag::PlayCounter(value.trim().parse().ok()?),
        "PODCASTCATEGORY" | "PODCAST_CATEGORY" | "TCAT" => {
            StandardTag::PodcastCategory(value.to_owned().into())
        }
        "PODCASTDESCRIPTION" | "PODCAST_DESCRIPTION" | "TDES" => {
            StandardTag::PodcastDescription(value.to_owned().into())
        }
        "PCST" | "PODCASTFLAG" | "PODCAST_FLAG" => StandardTag::PodcastFlag(match value.trim() {
            "true" | "yes" | "1" | "True" => true,
            "false" | "no" | "0" | "False" => false,
            _ => return None,
        }),
        "PODCASTKEYWORDS" | "PODCAST_KEYWORDS" | "TKWD" => {
            StandardTag::PodcastKeywords(value.to_owned().into())
        }
        "COM.APPLE.ITUNES:PRODUCER" | "IPRO" | "PRODUCER" => {
            StandardTag::Producer(value.to_owned().into())
        }
        "PRODUCTIONCOPYRIGHT" | "PRODUCTION_COPYRIGHT" | "TPRO" => {
            StandardTag::ProductionCopyright(value.to_owned().into())
        }
        "PRODUCTIONDESIGNER" | "PRODUCTION_DESIGNER" => {
            StandardTag::ProductionDesigner(value.to_owned().into())
        }
        "PRODUCTIONSTUDIO" | "PRODUCTION_STUDIO" => {
            StandardTag::ProductionStudio(value.to_owned().into())
        }
        "PURCHASEDATE" | "PURCHASE_DATE" => StandardTag::PurchaseDate(value.to_owned().into()),
        "AGES" | "IRTD" | "RATING" => StandardTag::Rating(
            value
                .trim()
                .parse::<u32>()
                .ok()
                .filter(|percent| return *percent <= 100)?
                * 10_000,
        ),
        "DATE" | "ICRD" | "IDIT" | "RECORDINGDATE" | "RECORDING_DATE" | "RECORD_DATE" | "TDAT"
        | "TDRC" | "TRDA" | "©DAY" => StandardTag::RecordingDate(value.to_owned().into()),
        "RECORDINGLOCATION" | "RECORDING_LOCATION" | "RECORD_LOCATION" => {
            StandardTag::RecordingLocation(value.to_owned().into())
        }
        "DTIM" | "RECORDINGTIME" | "RECORDING_TIME" | "TIME" => {
            StandardTag::RecordingTime(value.to_owned().into())
        }
        "RECORDINGYEAR" | "RECORDING_YEAR" | "TYER" | "YEAR" => {
            StandardTag::RecordingYear(value.trim().parse().ok()?)
        }
        "COM.APPLE.ITUNES:MUSICBRAINZ_ALBUM_RELEASE_COUNTRY"
        | "ICNT"
        | "RELEASECOUNTRY"
        | "RELEASE_COUNTRY" => StandardTag::ReleaseCountry(value.to_owned().into()),
        "COM.APPLE.ITUNES:RELEASEDATE" | "RELEASEDATE" | "RELEASE_DATE" => {
            StandardTag::ReleaseDate(value.to_owned().into())
        }
        "RELEASETIME" | "RELEASE_TIME" | "TDRL" => {
            StandardTag::ReleaseTime(value.to_owned().into())
        }
        "RELEASEYEAR" | "RELEASE_YEAR" => StandardTag::ReleaseYear(value.trim().parse().ok()?),
        "COM.APPLE.ITUNES:REMIXER" | "REMIXER" | "TPE4" => {
            StandardTag::Remixer(value.to_owned().into())
        }
        "COM.APPLE.ITUNES:REPLAYGAIN_ALBUM_GAIN"
        | "REPLAYGAINALBUMGAIN"
        | "REPLAYGAIN_ALBUM_GAIN"
        | "REPLAY_GAIN_ALBUM_GAIN" => StandardTag::ReplayGainAlbumGain(value.to_owned().into()),
        "COM.APPLE.ITUNES:REPLAYGAIN_ALBUM_PEAK"
        | "REPLAYGAINALBUMPEAK"
        | "REPLAYGAIN_ALBUM_PEAK"
        | "REPLAY_GAIN_ALBUM_PEAK" => StandardTag::ReplayGainAlbumPeak(value.to_owned().into()),
        "COM.APPLE.ITUNES:REPLAYGAIN_ALBUM_RANGE"
        | "REPLAYGAINALBUMRANGE"
        | "REPLAY_GAIN_ALBUM_RANGE" => StandardTag::ReplayGainAlbumRange(value.to_owned().into()),
        "REPLAYGAINREFERENCELOUDNESS"
        | "REPLAYGAIN_REFERENCE_LOUDNESS"
        | "REPLAY_GAIN_REFERENCE_LOUDNESS" => {
            StandardTag::ReplayGainReferenceLoudness(value.to_owned().into())
        }
        "COM.APPLE.ITUNES:REPLAYGAIN_TRACK_GAIN"
        | "REPLAYGAINTRACKGAIN"
        | "REPLAYGAIN_TRACK_GAIN"
        | "REPLAY_GAIN_TRACK_GAIN" => StandardTag::ReplayGainTrackGain(value.to_owned().into()),
        "COM.APPLE.ITUNES:REPLAYGAIN_TRACK_PEAK"
        | "REPLAYGAINTRACKPEAK"
        | "REPLAYGAIN_TRACK_PEAK"
        | "REPLAY_GAIN_TRACK_PEAK" => StandardTag::ReplayGainTrackPeak(value.to_owned().into()),
        "COM.APPLE.ITUNES:REPLAYGAIN_TRACK_RANGE"
        | "REPLAYGAINTRACKRANGE"
        | "REPLAY_GAIN_TRACK_RANGE" => StandardTag::ReplayGainTrackRange(value.to_owned().into()),
        "SCREENPLAYAUTHOR" | "SCREENPLAY_AUTHOR" => {
            StandardTag::ScreenplayAuthor(value.to_owned().into())
        }
        "COM.APPLE.ITUNES:SCRIPT" | "SCRIPT" => StandardTag::Script(value.to_owned().into()),
        "SOLOIST" => StandardTag::Soloist(value.to_owned().into()),
        "ALBUMSORT" | "SOAL" | "SORTALBUM" | "SORT_ALBUM" | "TSOA" => {
            StandardTag::SortAlbum(value.to_owned().into())
        }
        "ALBUMARTISTSORT" | "SOAA" | "SORTALBUMARTIST" | "SORT_ALBUM_ARTIST" | "TSO2" => {
            StandardTag::SortAlbumArtist(value.to_owned().into())
        }
        "ARTISTSORT" | "SOAR" | "SORTARTIST" | "SORT_ARTIST" | "TSOP" => {
            StandardTag::SortArtist(value.to_owned().into())
        }
        "SORTCOLLECTIONTITLE" | "SORT_COLLECTION_TITLE" => {
            StandardTag::SortCollectionTitle(value.to_owned().into())
        }
        "COMPOSERSORT" | "SORTCOMPOSER" | "SORT_COMPOSER" | "TSOC" => {
            StandardTag::SortComposer(value.to_owned().into())
        }
        "SORTEDITIONTITLE" | "SORT_EDITION_TITLE" => {
            StandardTag::SortEditionTitle(value.to_owned().into())
        }
        "SORTMOVIETITLE" | "SORT_MOVIE_TITLE" => {
            StandardTag::SortMovieTitle(value.to_owned().into())
        }
        "SORTOPUSTITLE" | "SORT_OPUS_TITLE" => StandardTag::SortOpusTitle(value.to_owned().into()),
        "SORTPARTTITLE" | "SORT_PART_TITLE" => StandardTag::SortPartTitle(value.to_owned().into()),
        "SONM" | "SORTTRACKTITLE" | "SORT_TRACK_TITLE" | "TITLESORT" | "TSOT" => {
            StandardTag::SortTrackTitle(value.to_owned().into())
        }
        "SORTTVEPISODETITLE" | "SORT_TV_EPISODE_TITLE" => {
            StandardTag::SortTvEpisodeTitle(value.to_owned().into())
        }
        "SORTTVSEASONTITLE" | "SORT_TV_SEASON_TITLE" => {
            StandardTag::SortTvSeasonTitle(value.to_owned().into())
        }
        "SORTTVSERIESTITLE" | "SORT_TV_SERIES_TITLE" => {
            StandardTag::SortTvSeriesTitle(value.to_owned().into())
        }
        "SORTVOLUMETITLE" | "SORT_VOLUME_TITLE" => {
            StandardTag::SortVolumeTitle(value.to_owned().into())
        }
        "SUBJECT" => StandardTag::Subject(value.to_owned().into()),
        "SUMMARY" => StandardTag::Summary(value.to_owned().into()),
        "LDES" | "SYNOPSIS" => StandardTag::Synopsis(value.to_owned().into()),
        "TAGGINGDATE" | "TAGGING_DATE" | "TDTG" => {
            StandardTag::TaggingDate(value.to_owned().into())
        }
        "TERMSOFUSE" | "TERMS_OF_USE" => StandardTag::TermsOfUse(value.to_owned().into()),
        "THANKS" => StandardTag::Thanks(value.to_owned().into()),
        "TMDBMOVIEID" | "TMDB_MOVIE_ID" => StandardTag::TmdbMovieId(value.to_owned().into()),
        "TMDBSERIESID" | "TMDB_SERIES_ID" => StandardTag::TmdbSeriesId(value.to_owned().into()),
        "IPRT" | "ITRK" | "TRACK" | "TRACKNUMBER" | "TRACK_NUMBER" | "TRCK" | "TRKN" => {
            StandardTag::TrackNumber(value.trim().parse().ok()?)
        }
        "COM.APPLE.ITUNES:SUBTITLE" | "SUBTITLE" | "TIT3" | "TRACKSUBTITLE" | "TRACK_SUBTITLE" => {
            StandardTag::TrackSubtitle(value.to_owned().into())
        }
        "INAM" | "TIT2" | "TITL" | "TITLE" | "TRACKTITLE" | "TRACK_TITLE" | "©NAM" => {
            StandardTag::TrackTitle(value.to_owned().into())
        }
        "IFRM" | "TOTALTRACKS" | "TRACKTOTAL" | "TRACK_TOTAL" => {
            StandardTag::TrackTotal(value.trim().parse().ok()?)
        }
        "TUNING" => StandardTag::Tuning(value.to_owned().into()),
        "TVDBEPISODEID" | "TVDB_EPISODE_ID" => StandardTag::TvdbEpisodeId(value.to_owned().into()),
        "TVDBMOVIEID" | "TVDB_MOVIE_ID" => StandardTag::TvdbMovieId(value.to_owned().into()),
        "TVDBSERIESID" | "TVDB_SERIES_ID" => StandardTag::TvdbSeriesId(value.to_owned().into()),
        "TVEPISODENUMBER" | "TV_EPISODE_NUMBER" => {
            StandardTag::TvEpisodeNumber(value.trim().parse().ok()?)
        }
        "TVEPISODETITLE" | "TV_EPISODE_TITLE" => {
            StandardTag::TvEpisodeTitle(value.to_owned().into())
        }
        "TVEPISODETOTAL" | "TV_EPISODE_TOTAL" => {
            StandardTag::TvEpisodeTotal(value.trim().parse().ok()?)
        }
        "TVNETWORK" | "TV_NETWORK" => StandardTag::TvNetwork(value.to_owned().into()),
        "TVSEASONNUMBER" | "TV_SEASON_NUMBER" => {
            StandardTag::TvSeasonNumber(value.trim().parse().ok()?)
        }
        "TVSEASONTITLE" | "TV_SEASON_TITLE" => StandardTag::TvSeasonTitle(value.to_owned().into()),
        "TVSEASONTOTAL" | "TV_SEASON_TOTAL" => {
            StandardTag::TvSeasonTotal(value.trim().parse().ok()?)
        }
        "TVSERIESTITLE" | "TV_SERIES_TITLE" => StandardTag::TvSeriesTitle(value.to_owned().into()),
        "RELATED" | "URL" | "WXXX" => StandardTag::Url(value.to_owned().into()),
        "URLARTIST" | "URL_ARTIST" | "WOAR" => StandardTag::UrlArtist(value.to_owned().into()),
        "URLCOPYRIGHT" | "URL_COPYRIGHT" | "WCOP" => {
            StandardTag::UrlCopyright(value.to_owned().into())
        }
        "URLINTERNETRADIO" | "URL_INTERNET_RADIO" | "WORS" => {
            StandardTag::UrlInternetRadio(value.to_owned().into())
        }
        "URLLABEL" | "URL_LABEL" | "WPUB" => StandardTag::UrlLabel(value.to_owned().into()),
        "URLOFFICIAL" | "URL_OFFICIAL" | "WOAF" => {
            StandardTag::UrlOfficial(value.to_owned().into())
        }
        "URLPAYMENT" | "URL_PAYMENT" | "WPAY" => StandardTag::UrlPayment(value.to_owned().into()),
        "URLPODCAST" | "URL_PODCAST" | "WFED" => StandardTag::UrlPodcast(value.to_owned().into()),
        "URLPURCHASE" | "URL_PURCHASE" | "WCOM" => {
            StandardTag::UrlPurchase(value.to_owned().into())
        }
        "URLSOURCE" | "URL_SOURCE" | "WOAS" => StandardTag::UrlSource(value.to_owned().into()),
        "TVER" | "VERSION" => StandardTag::Version(value.to_owned().into()),
        "VOLUMENUMBER" | "VOLUME_NUMBER" => StandardTag::VolumeNumber(value.trim().parse().ok()?),
        "VOLUMETITLE" | "VOLUME_TITLE" => StandardTag::VolumeTitle(value.to_owned().into()),
        "VOLUMETOTAL" | "VOLUME_TOTAL" => StandardTag::VolumeTotal(value.trim().parse().ok()?),
        "WORK" => StandardTag::Work(value.to_owned().into()),
        "BOOK_AUTHOR" => StandardTag::Author(value.to_owned().into()),
        "AUTHOR" | "IWRI" | "WRITER" => StandardTag::Writer(value.to_owned().into()),
        "WRITTENDATE" | "WRITTEN_DATE" => StandardTag::WrittenDate(value.to_owned().into()),
        _ => return None,
    });
}

// SPDX-License-Identifier: MPL-2.0
// Adapted from Symphonia (the previous player fork).
// Copyright (c) 2019-2026 The Project Symphonia Developers.
//
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The typed values consumed by the player's File details layout.
//! The kinds,
//! their words,
//! their groups and how their values are read live in `standard_tag_table.rs`.
//! Only the types from symphonia-core/src/meta.rs are retained here.
//! The format readers own their own tag parsing and storage.

/// Import the shared reference-counted text owner.
/// What:
///     `Arc<String>` is a reference-counted shared pointer to an owned string.
///     Its siblings are `Rc<String>` and plain `String`.
/// Why:
///     One parsed tag text can be cloned into several rows without copying it,
///     and rows are sent to another thread in the apps,
/// which `Rc` cannot do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TypeScript strings are shared by reference already.
/// ```
use std::sync::Arc;

/// iTunes parental advisory values after converting their numeric representation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ContentAdvisory {
    /// No advisory is recorded.
    None,
    /// Explicit content is marked.
    Explicit,
    /// Censored content is marked.
    Censored,
}

/// Which part of the D188 list a tag belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Section {
    /// The recording's own rows,
    /// without a heading.
    Recording,
    /// The File group.
    File,
    /// The People group.
    People,
    /// The Release group.
    Release,
    /// The levels written in the file.
    WrittenLevels,
    /// Comments and lyrics.
    Comments,
    /// Links and numbers.
    Links,
    /// Other tags,
    /// including sort names.
    Other,
}

/// The role a value plays when rows of one tag are put together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// A plain value.
    Plain,
    /// A track number in a track pair.
    TrackNumber,
    /// A track total in a track pair.
    TrackTotal,
    /// A disc number in a disc pair.
    DiscNumber,
    /// A disc total in a disc pair.
    DiscTotal,
    /// A movement number in a movement pair.
    MovementNumber,
    /// A movement total in a movement pair.
    MovementTotal,
    /// A part number in a part pair.
    PieceNumber,
    /// A part total in a part pair.
    PieceTotal,
    /// A volume number in a volume pair.
    VolumeNumber,
    /// A volume total in a volume pair.
    VolumeTotal,
    /// A TV season number in a season pair.
    SeasonNumber,
    /// A TV season total in a season pair.
    SeasonTotal,
    /// A TV episode number in an episode pair.
    EpisodeNumber,
    /// A TV episode total in an episode pair.
    EpisodeTotal,
    /// A release or recording date,
    /// with its exactness rank.
    Date {
        /// Larger ranks are more exact.
        rank: u8,
    },
    /// An original date,
    /// with its exactness rank.
    OriginalDate {
        /// Larger ranks are more exact.
        rank: u8,
    },
}

/// How a standard tag value is read from the file and written for File details.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ValueKind {
    /// Text shown on one line beside its label.
    Text,
    /// Long text shown below its label over the whole width.
    Prose,
    /// Unsigned whole number without a unit.
    Unsigned,
    /// Small unsigned number with its own width.
    Small,
    /// Year number with its own width.
    Year,
    /// Tempo in beats per minute.
    Tempo,
    /// Rating in percent scaled by ten thousand.
    Rating,
    /// Yes or no flag.
    Flag,
    /// Parental advisory choice.
    Advisory,
}

/// One row of the standard tag table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TagRow {
    /// Fixed kind name that readers and tests use to choose this row.
    pub(crate) name: &'static str,
    /// Plain English label shown in File details.
    pub(crate) label: &'static str,
    /// Group that holds the row.
    pub(crate) section: Section,
    /// How the value joins other values of the same kind.
    pub(crate) part: Part,
    /// How the raw tag text is read and the typed value is shown.
    pub(crate) value_kind: ValueKind,
    /// Normalized raw tag names that mean this kind.
    pub(crate) aliases: &'static [&'static str],
}

/// The typed value a standard tag holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TagValue {
    /// Shared text value.
    Text(
        /// The shared string holding the tag text.
        Arc<String>,
    ),
    /// Unsigned whole number value.
    Number(
        /// The number read from the tag.
        u64,
    ),
    /// Rating value in percent scaled by ten thousand.
    Rating(
        /// Rating in parts per million.
        u32,
    ),
    /// Yes or no value.
    YesNo(
        /// The flag read from the tag.
        bool,
    ),
    /// Parental advisory value.
    Advisory(
        /// The advisory choice read from the tag.
        ContentAdvisory,
    ),
}

/// One standard tag as its table row and typed value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StandardTag {
    /// Table row of the kind.
    pub(crate) row: &'static TagRow,
    /// Value read from the file.
    pub(crate) value: TagValue,
}

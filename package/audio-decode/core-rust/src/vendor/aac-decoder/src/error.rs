// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! Why data could not be decoded.

use std::fmt;

/// Why a stream,
/// or a part of one,
/// could not be decoded.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The data ended within the syntax it holds.
    /// Where the data arrives in
    /// parts,
    /// more of it may complete the syntax.
    Truncated,
    /// The data breaks the syntax or the semantics of the standards.
    Invalid(Invalid),
    /// The data is valid,
    /// but uses something this decoder does not decode.
    Unsupported(Unsupported),
}

/// What makes data invalid.
/// Its [`Display`](fmt::Display) names the field
/// or the rule that the data breaks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invalid(pub(crate) &'static str);

/// What a stream uses that this decoder does not decode.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Unsupported {
    /// An MPEG-2 AAC profile other than Low Complexity:
    /// 0 for Main,
    /// 2 for
    /// Scalable Sampling Rate.
    Profile(u8),
    /// An MPEG-4 audio object type other than AAC LC,
    /// or SBR or PS over AAC
    /// LC,
    /// by its number in ISO/IEC 14496-3:
    /// for example 1 for AAC Main,
    /// 4
    /// for AAC LTP,
    /// 23 for ER AAC LD.
    ObjectType(u8),
    /// Frames of this many samples,
    /// other than 1024: 960.
    FrameLength(u16),
    /// AAC LC that depends on a core coder.
    CoreCoder,
}

impl Error {
    pub(crate) fn invalid(what: &'static str) -> Self {
        Self::Invalid(Invalid(what))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated => f.write_str("the data ends within its syntax"),
            Self::Invalid(invalid) => write!(f, "invalid data: {invalid}"),
            Self::Unsupported(unsupported) => write!(f, "unsupported: {unsupported}"),
        }
    }
}

impl Invalid {
    /// The field or the rule that the data breaks,
    /// as its
    /// [`Display`](fmt::Display) gives it.
    pub fn reason(&self) -> &'static str {
        self.0
    }
}

impl fmt::Display for Invalid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl fmt::Display for Unsupported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Profile(0) => f.write_str("the MPEG-2 AAC Main profile"),
            Self::Profile(2) => f.write_str("the MPEG-2 AAC Scalable Sampling Rate profile"),
            Self::Profile(profile) => write!(f, "MPEG-2 AAC profile {profile}"),
            Self::ObjectType(object_type) => write!(f, "audio object type {object_type}"),
            Self::FrameLength(samples) => write!(f, "frames of {samples} samples"),
            Self::CoreCoder => f.write_str("AAC that depends on a core coder"),
        }
    }
}

impl std::error::Error for Error {}

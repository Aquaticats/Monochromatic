// SPDX-License-Identifier: LGPL-3.0-or-later
//! Packet assembly and Vorbis header layout from Vorbis I appendix A.2.
//! The identification packet occupies its own page.
//! Comment and setup packets
//! may share a page or span pages,
//! but audio starts on a fresh page.

use crate::ogg::page::{
    Page,
    Pages,
    invalid,
};
use crate::vorbis::Decoder;
use std::io::{
    self,
    Read,
};

/// The existing player accepted up to 16 MiB per partial Ogg packet
/// (Symphonia's symphonia-format-ogg/src/logical.rs LogicalStream::MAX_PACKET_LEN).
/// Retain that bound across continuation pages,
/// including artwork and setup tables.
const PACKET_LIMIT: usize = 16 * 1024 * 1024;

/// What:
/// Append one packet fragment after checking the cumulative size.
/// Why:
/// Neither the number of continuation pages nor a comment length
/// can be trusted as an allocation size.
/// In TypeScript,
/// `checkSize(buffer.length + fragment.length); buffer.append(fragment)`.
fn append(
    partial: &mut Vec<u8>,
    fragment: &[u8],
) -> io::Result<()> {
    // Partial cannot exceed PACKET_LIMIT and a page is at most 65,307 bytes.
    if partial.len() + fragment.len() > PACKET_LIMIT {
        return Err(invalid(
            "Vorbis packet exceeds the player's Ogg packet limit",
        ));
    }
    partial.extend_from_slice(fragment);
    return Ok(());
}

/// What:
/// Split a verified Ogg page into packets in decode order.
/// Why:
/// A lace of 255 continues a packet.
/// A shorter lace terminates it,
/// including a zero after a whole number of 255-byte segments.
/// In TypeScript,
/// `return splitSegments(page, unfinishedPacket)`.
pub(super) fn assemble(
    page: &Page,
    partial: &mut Vec<u8>,
) -> io::Result<Vec<Vec<u8>>> {
    if !page.laces.is_empty() && page.continued == partial.is_empty() {
        return Err(invalid(
            "Ogg Vorbis packet continuation has no matching prefix",
        ));
    }
    let mut packets = Vec::with_capacity(page.laces.len());
    let mut start = 0;
    let mut end = 0;
    // The page reader verified that the segment lengths sum to exactly body.len().
    for &size in &page.laces {
        end += usize::from(size);
        if size != u8::MAX {
            let fragment = &page.body[start..end];
            if partial.is_empty() {
                packets.push(fragment.to_vec());
            } else {
                append(partial, fragment)?;
                packets.push(std::mem::take(partial));
            }
            start = end;
        }
    }
    append(partial, &page.body[start..])?;
    if page.last && !partial.is_empty() {
        return Err(invalid("Final Ogg Vorbis page ends inside a packet"));
    }
    return Ok(packets);
}

/// What:
/// Consume all three ordered Vorbis headers before the first audio page.
/// Why:
/// The setup packet contains the mode table needed for packet timing.
/// In TypeScript,
/// `const decoder = new Decoder(id, comment, setup)`.
pub(super) fn headers<R: Read>(
    pages: &mut Pages<R>,
    identification: &Page,
) -> io::Result<Decoder> {
    // Vorbis I section 4.2.2 fixes the identification header at 30 bytes.
    if identification.last || identification.granule != 0 || identification.laces != [30] {
        return Err(invalid("Expected a single Vorbis identification packet"));
    }
    let mut partial = Vec::new();
    let mut comment: Option<Vec<u8>> = None;
    loop {
        let page = pages.next()?;
        if page.last || page.laces.is_empty() {
            return Err(invalid("Incomplete Ogg Vorbis headers"));
        }
        let mut complete = assemble(&page, &mut partial)?.into_iter();
        // A page that completes no packet may use the Ogg sentinel -1.
        if page.granule != 0 && !(complete.len() == 0 && page.granule == -1) {
            return Err(invalid("Ogg Vorbis headers have a nonzero sample position"));
        }
        if comment.is_none() {
            comment = complete.next();
        }
        if let Some(setup) = complete.next() {
            if complete.len() != 0 || !partial.is_empty() {
                return Err(invalid("Vorbis audio must start on a new Ogg page"));
            }
            let tags = comment.as_deref().expect("setup follows a comment packet");
            return Decoder::new(&identification.body, tags, &setup);
        }
    }
}

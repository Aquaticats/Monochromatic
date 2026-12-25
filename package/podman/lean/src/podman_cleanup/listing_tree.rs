//! What:
//! Who is built on whom among the listed images,
//! when each was made and how many bytes each holds.
//! Why:
//! The judgement and the removals both walk the parents the listing names,
//! and nothing else is asked about them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class ListingTree { parent(id): string | undefined; created(id): number; ownBytes(id): number }
//! ```
/// Imports one image row.
use super::podman_api::Image;
/// The tables the listing is read into.
use std::collections::HashMap;

/// The listing,
/// by image id.
pub struct ListingTree<'a> {
    /// The first listed row of each image.
    rows: HashMap<&'a str, &'a Image>,
}

/// What the listing says about one image and the one under it.
impl<'a> ListingTree<'a> {
    /// The tree of these rows.
    pub fn of(images: &'a [Image]) -> ListingTree<'a> {
        let mut rows: HashMap<&str, &Image> = HashMap::new();
        for row in images {
            rows.entry(row.id.as_str()).or_insert(row);
        }
        return ListingTree {
            rows,
        };
    }

    /// The listed image this one is built on.
    pub fn parent(
        &self,
        id: &str,
    ) -> Option<&'a str> {
        let row: &Image = self.rows.get(id)?;
        let under: &Image = self.rows.get(row.parent.as_str())?;
        return Some(under.id.as_str());
    }

    /// When the image was made,
    /// zero for one the listing does not hold.
    pub fn created(
        &self,
        id: &str,
    ) -> i64 {
        return match self.rows.get(id) {
            Some(row) => row.created,
            None => 0,
        };
    }

    /// The bytes one image holds of its own:
    /// the listed size includes the parent's.
    pub fn own_bytes(
        &self,
        id: &str,
    ) -> u64 {
        let listed: u64 = match self.rows.get(id) {
            Some(row) => row.size,
            None => 0,
        };
        let mut below: u64 = 0;
        if let Some(parent) = self.parent(id)
            && let Some(row) = self.rows.get(parent)
        {
            below = row.size;
        }
        return listed.saturating_sub(below);
    }
}

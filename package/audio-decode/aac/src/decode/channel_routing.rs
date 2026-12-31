//! Routing of AAC element tags to decoder instances and output channels.
//!
//! What:
//!     `get_che` finds (or allocates while discovering) the element slot for a syntax element type and its tag,
//!     including the fallback cascade FFmpeg uses for mis-tagged streams;
//!     `output_configure` builds the output layout and allocates their elements;
//!     `discovered_layout` assigns positions to elements seen in arrival order.
//! Why:
//!     AAC names elements by a 4-bit tag and the configuration says where each sits;
//!     a stream may also declare no configuration and let its first frame define the layout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class Decoder { getChe(ty: number, tag: number): [number, number] | undefined; outputConfigure(map: Tag[]): void; }
//! ```

/// What:
///     `Element` and the layout types routing allocates and matches.
/// Why:
///     the module is split by role,
///     so each sibling lists the names it uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import from ./element.ts
/// ```
use super::element::Element;
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use super::layout::{
    self,
    OutputConfig,
    TYPE_CCE,
    TYPE_CPE,
    TYPE_LFE,
    TYPE_SCE,
    Tag,
};

/// What:
///     the methods grouped on the type named on this `impl` line.
/// Why:
///     grouping methods on one type keeps its state and its operations together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class C { /* methods */ }
/// ```
impl super::Decoder {
    /// Positions for elements discovered in arrival order:
    /// a sequence matching a standard configuration takes that configuration's positions.
    pub(super) fn discovered_layout(rows: Vec<Tag>) -> Vec<Tag> {
        for cc in [1u8, 2, 3, 4, 5, 6, 7] {
            if let Some(std_rows) = layout::default_layout(cc, false)
                && std_rows.len() == rows.len()
                && same_element_types(&std_rows, &rows)
            {
                let mut tagged = Vec::with_capacity(rows.len());
                for (standard, discovered) in std_rows.iter().zip(&rows) {
                    tagged.push(Tag {
                        syn_ele: discovered.syn_ele,
                        id: discovered.id,
                        pos: standard.pos,
                    });
                }
                return tagged;
            }
        }
        let mut placed = Vec::with_capacity(rows.len());
        for row in rows {
            let pos = if row.syn_ele == TYPE_LFE {
                layout::POS_LFE
            } else if row.syn_ele == TYPE_CCE {
                layout::POS_CC
            } else {
                layout::POS_FRONT
            };
            placed.push(Tag {
                syn_ele: row.syn_ele,
                id: row.id,
                pos,
            });
        }
        return placed;
    }

    /// What:
    ///     a function of this module.
    /// Why:
    ///     another function here calls it for its step of decoding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function name(...) { /* ... */ }
    /// ```
    pub(crate) fn ps_on(&self) -> bool {
        return self.ps_state == Some(true);
    }

    /// What:
    ///     a function of this module.
    /// Why:
    ///     another function here calls it for its step of decoding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function name(...) { /* ... */ }
    /// ```
    pub(super) fn output_configure(
        &mut self,
        map: Vec<Tag>,
    ) {
        self.oc = OutputConfig::configure(map, self.ps_on());
        self.discovery = None;
        for ty in 0..4 {
            for iid in 0..16 {
                if self.oc.allocated[ty][iid] && self.elements[ty][iid].is_none() {
                    self.elements[ty][iid] = Some(Box::new(Element::new(self.syntax.aot)));
                }
            }
        }
    }

    /// Whether an SBR fill payload has been seen (implicit HE-AAC signalling).
    #[must_use]
    pub fn saw_sbr(&self) -> bool {
        return self.saw_sbr;
    }

    /// The output channel count of the current configuration.
    #[must_use]
    pub fn channels(&self) -> usize {
        return self.oc.channels();
    }

    /// What:
    ///     a function of this module.
    /// Why:
    ///     another function here calls it for its step of decoding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function name(...) { /* ... */ }
    /// ```
    fn instance(
        &self,
        ty: u8,
        iid: u8,
    ) -> Option<(usize, usize)> {
        let (t, i) = (ty as usize, iid as usize);
        if self.elements[t][i].is_some() {
            return Some((t, i));
        } else {
            return None;
        }
    }

    /// `ff_aac_get_che`:
    /// route an element (type,
    /// tag) to its instance.
    pub(super) fn get_che(
        &mut self,
        ty: u8,
        tag: u8,
    ) -> Option<(usize, usize)> {
        if let Some(rows) = self.discovery.as_mut() {
            let t = ty as usize;
            if self.oc.tag_to_instance[t][tag as usize].is_none() {
                let mut iid = 0u8;
                for row in rows.iter() {
                    if row.syn_ele == ty {
                        iid += 1;
                    }
                }
                rows.push(Tag {
                    syn_ele: ty,
                    id: tag,
                    pos: layout::POS_FRONT,
                });
                self.oc.tag_to_instance[t][tag as usize] = Some(iid);
                if self.elements[t][iid as usize].is_none() {
                    self.elements[t][iid as usize] = Some(Box::new(Element::new(self.syntax.aot)));
                }
            }
            let iid = self.oc.tag_to_instance[t][tag as usize]?;
            return self.instance(ty, iid);
        }
        if self.chan_config == 0 {
            let iid = self.oc.tag_to_instance[ty as usize][tag as usize]?;
            return self.instance(ty, iid);
        }
        if self.tags_mapped == 0 && ty == TYPE_CPE && self.chan_config == 1 {
            // Mono configuration carrying a CPE: decode as stereo.
            // Cannot fail: channel configuration 2 always has a default layout.
            self.output_configure(layout::default_layout(2, false).unwrap());
            self.chan_config = 2;
            self.ps_state = Some(false);
        }
        if self.tags_mapped == 0 && ty == TYPE_SCE && self.chan_config == 2 {
            // Stereo configuration carrying SCEs: two front SCEs.
            self.output_configure(vec![
                Tag {
                    syn_ele: TYPE_SCE,
                    id: 0,
                    pos: layout::POS_FRONT,
                },
                Tag {
                    syn_ele: TYPE_SCE,
                    id: 1,
                    pos: layout::POS_FRONT,
                },
            ]);
            if self.sbr_state == Some(true) {
                self.ps_state = None;
            }
        }
        let cc = self.chan_config;
        let tm = self.tags_mapped;

        // The fall-through cascade of the reference's switch on chan_config.
        let level = match cc {
            14 => 0,
            13 => 1,
            12 | 7 => 2,
            11 => 3,
            6 => 4,
            5 => 5,
            4 => 6,
            3 | 2 => 7,
            1 => 8,
            _ => 9,
        };
        if level <= 0 && tm > 2 && ((ty == TYPE_CPE && tag < 3) || (ty == TYPE_LFE && tag < 1)) {
            return self.hit(ty as usize, tag as usize);
        }
        if level <= 1
            && tm > 3
            && ((ty == TYPE_CPE && tag < 8)
                || (ty == TYPE_SCE && tag < 6)
                || (ty == TYPE_LFE && tag < 2))
        {
            return self.hit(ty as usize, tag as usize);
        }
        if level <= 2 && tm == 3 && ty == TYPE_CPE {
            return self.hit(TYPE_CPE as usize, 2);
        }
        if level <= 3 && tm == 3 && ty == TYPE_SCE {
            return self.hit(TYPE_SCE as usize, 1);
        }
        if level <= 4 && tm + 1 == tags_per_channel_config(cc) && (ty == TYPE_LFE || ty == TYPE_SCE)
        {
            return self.hit(TYPE_LFE as usize, 0);
        }
        if level <= 5 && tm == 2 && ty == TYPE_CPE {
            return self.hit(TYPE_CPE as usize, 1);
        }
        if level <= 6 {
            if tm + 1 == tags_per_channel_config(cc) && (ty == TYPE_LFE || ty == TYPE_SCE) {
                return self.hit(TYPE_SCE as usize, 1);
            }
            if tm == 2 && cc == 4 && ty == TYPE_SCE {
                return self.hit(TYPE_SCE as usize, 1);
            }
        }
        if level <= 7 {
            if tm == usize::from(cc != 2) && ty == TYPE_CPE {
                return self.hit(TYPE_CPE as usize, 0);
            } else if tm == 1 && cc == 2 && ty == TYPE_SCE {
                return self.hit(TYPE_SCE as usize, 1);
            }
        }
        if level <= 8 && tm == 0 && ty == TYPE_SCE {
            return self.hit(TYPE_SCE as usize, 0);
        }
        return None;
    }

    /// What:
    ///     a function of this module.
    /// Why:
    ///     another function here calls it for its step of decoding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function name(...) { /* ... */ }
    /// ```
    pub(super) fn el(
        &mut self,
        at: (usize, usize),
    ) -> &mut Element {
        // Cannot fail: `at` comes from `get_che`, which returns only allocated slots (`instance`).
        return self.elements[at.0][at.1].as_mut().unwrap();
    }

    /// What:
    ///     `hit` counts this routed element and returns its allocated slot.
    /// Why:
    ///     Every successful step of the routing cascade increments the arrival counter and asks `instance`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hit(t: number, i: number): [number, number] | undefined {
    ///   this.tagsMapped += 1;
    ///   return this.instance(t, i);
    /// }
    /// ```
    fn hit(
        &mut self,
        t: usize,
        i: usize,
    ) -> Option<(usize, usize)> {
        self.tags_mapped += 1;
        return self.instance(t as u8, i as u8);
    }
}

/// What:
///     `same_element_types` checks that the standard layout and the discovered row list have the same element types in order.
/// Why:
///     Discovery matches a standard configuration by element sequence,
///     then takes its speaker positions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sameElementTypes(a: Tag[], b: Tag[]): boolean { return a.every((row, i) => row.synEle === b[i].synEle); }
/// ```
fn same_element_types(
    standard: &[Tag],
    discovered: &[Tag],
) -> bool {
    for (a, b) in standard.iter().zip(discovered) {
        if a.syn_ele != b.syn_ele {
            return false;
        }
    }
    return true;
}

/// What:
///     `tags_per_channel_config` returns how many element tags the standard channel configuration expects.
/// Why:
///     The routing cascade uses the expected count to recognise the last element of a configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAGS_PER_CONFIG = [0, 1, 1, 2, 3, 3, 4, 5, 0, 0, 0, 5, 5, 16, 5, 0];
/// function tagsPerChannelConfig(c: number): number { return TAGS_PER_CONFIG[c & 15]; }
/// ```
fn tags_per_channel_config(c: u8) -> usize {
    return [0, 1, 1, 2, 3, 3, 4, 5, 0, 0, 0, 5, 5, 16, 5, 0][c as usize & 15];
}

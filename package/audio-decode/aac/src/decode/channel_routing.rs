use super::element::Element;
use super::layout::{
    self,
    OutputConfig,
    TYPE_CCE,
    TYPE_CPE,
    TYPE_LFE,
    TYPE_SCE,
    Tag,
};

impl super::Decoder {
    /// Positions for elements discovered in arrival order:
    /// a sequence matching a
    /// standard configuration takes that configuration's positions.
    pub(super) fn discovered_layout(rows: Vec<Tag>) -> Vec<Tag> {
        for cc in [1u8, 2, 3, 4, 5, 6, 7] {
            if let Some(std_rows) = layout::default_layout(cc, false)
                && std_rows.len() == rows.len()
                && std_rows
                    .iter()
                    .zip(&rows)
                    .all(|(a, b)| return a.syn_ele == b.syn_ele)
            {
                return std_rows
                    .iter()
                    .zip(&rows)
                    .map(|(a, b)| {
                        return Tag {
                            syn_ele: b.syn_ele,
                            id: b.id,
                            pos: a.pos,
                        };
                    })
                    .collect();
            }
        }
        return rows
            .into_iter()
            .map(|r| {
                return Tag {
                    pos: if r.syn_ele == TYPE_LFE {
                        layout::POS_LFE
                    } else if r.syn_ele == TYPE_CCE {
                        layout::POS_CC
                    } else {
                        layout::POS_FRONT
                    },
                    ..r
                };
            })
            .collect();
    }

    pub(crate) fn ps_on(&self) -> bool {
        return self.ps_state == Some(true);
    }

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
                let iid = rows.iter().filter(|r| return r.syn_ele == ty).count() as u8;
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
        let tags_per = |c: u8| -> usize {
            return [0, 1, 1, 2, 3, 3, 4, 5, 0, 0, 0, 5, 5, 16, 5, 0][c as usize & 15];
        };
        let hit = |s: &mut Self, t: usize, i: usize| -> Option<(usize, usize)> {
            s.tags_mapped += 1;
            return s.instance(t as u8, i as u8);
        };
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
            return hit(self, ty as usize, tag as usize);
        }
        if level <= 1
            && tm > 3
            && ((ty == TYPE_CPE && tag < 8)
                || (ty == TYPE_SCE && tag < 6)
                || (ty == TYPE_LFE && tag < 2))
        {
            return hit(self, ty as usize, tag as usize);
        }
        if level <= 2 && tm == 3 && ty == TYPE_CPE {
            return hit(self, TYPE_CPE as usize, 2);
        }
        if level <= 3 && tm == 3 && ty == TYPE_SCE {
            return hit(self, TYPE_SCE as usize, 1);
        }
        if level <= 4 && tm + 1 == tags_per(cc) && (ty == TYPE_LFE || ty == TYPE_SCE) {
            return hit(self, TYPE_LFE as usize, 0);
        }
        if level <= 5 && tm == 2 && ty == TYPE_CPE {
            return hit(self, TYPE_CPE as usize, 1);
        }
        if level <= 6 {
            if tm + 1 == tags_per(cc) && (ty == TYPE_LFE || ty == TYPE_SCE) {
                return hit(self, TYPE_SCE as usize, 1);
            }
            if tm == 2 && cc == 4 && ty == TYPE_SCE {
                return hit(self, TYPE_SCE as usize, 1);
            }
        }
        if level <= 7 {
            if tm == usize::from(cc != 2) && ty == TYPE_CPE {
                return hit(self, TYPE_CPE as usize, 0);
            } else if tm == 1 && cc == 2 && ty == TYPE_SCE {
                return hit(self, TYPE_SCE as usize, 1);
            }
        }
        if level <= 8 && tm == 0 && ty == TYPE_SCE {
            return hit(self, TYPE_SCE as usize, 0);
        }
        return None;
    }

    pub(super) fn el(
        &mut self,
        at: (usize, usize),
    ) -> &mut Element {
        // Cannot fail: `at` comes from `get_che`, which returns only allocated slots (`instance`).
        return self.elements[at.0][at.1].as_mut().unwrap();
    }

}

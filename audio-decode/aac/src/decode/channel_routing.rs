//! Routing of AAC element tags to decoder instances and output channels.
//!
//! What:
//!     AAC frames name each channel element (SCE,
//!     CPE,
//!     CCE or LFE) by a 4-bit tag,
//!     but the layout map gives elements dense instance numbers within each type
//!     and the order the player reads them.
//!     `get_che` turns an incoming `(type, tag)` into a `(type, instance)` slot in the decoder's element table,
//!     including FFmpeg's fallback rules for streams whose frame elements do not match their
//!     declared channel configuration.
//!     `output_configure` rebuilds the output layout and allocates the elements it needs,
//!     `discovered_layout` assigns speaker positions when a stream has no configuration map
//!     and learns its elements from the first frame in arrival order,
//!     and `ps_on`,
//!     `saw_sbr` and `channels` answer stream-shape questions.
//! Why:
//!     A song's first frame must connect each bitstream tag to exactly one persistent
//!     element state and output channel,
//!     so stereo tools,
//!     overlap history and coupling land on the right loudspeaker.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class Decoder {
//! //   getChe(ty: number, tag: number): [number, number] | undefined;
//! //   outputConfigure(map: Tag[]): void;
//! //   static discoveredLayout(rows: Tag[]): Tag[];
//! // }
//! ```

/// What:
///     `Element` is one channel element's persistent state in the decoder's element table:
///     its channels,
///     common-window flags,
///     M/S mask,
///     coupling data and SBR payload.
/// Why:
///     `instance` checks whether a slot holds an element,
///     `output_configure` allocates one per needed slot,
///     and `el` lends the mutable element to the frame parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Element } from './element.ts';
/// ```
use super::element::Element;
/// What:
///     `layout` is the layout module,
///     read here for `default_layout`,
///     `pce_layout`'s constants
///     (`POS_FRONT`,
///     `POS_LFE`,
///     `POS_CC`),
///     and `OutputConfig::configure`;
///     `OutputConfig` is the resolved layout type;
///     `TYPE_CCE`,
///     `TYPE_CPE`,
///     `TYPE_LFE` and `TYPE_SCE` are element type codes;
///     `Tag` is one layout row.
/// Why:
///     `output_configure` stores an `OutputConfig`,
///     `discovered_layout` builds and compares `Tag` rows with the standard layouts,
///     and the routing cascade compares incoming elements with the four type codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { layout, OutputConfig, TYPE_CCE, TYPE_CPE, TYPE_LFE, TYPE_SCE, Tag } from './layout.ts';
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
///     `impl super::Decoder` adds element routing and layout allocation to the decoder.
/// Why:
///     These operations sit between reading a frame's element tag and parsing its payload,
///     and they own the mutable `elements`,
///     `oc` and `tags_mapped` state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class Decoder { /* routing methods */ }
/// ```
impl super::Decoder {
    /// What:
    ///     `discovered_layout(rows)` turns a list of element rows collected in arrival order
    ///     (all starting with position front) into positioned rows.
    ///     If the row types match one of the standard configurations 1 through 7 in count
    ///     and element-type order,
    ///     each row takes that configuration's speaker positions
    ///     while keeping the stream's own element tags.
    ///     Otherwise each row is placed front,
    ///     except LFE rows at LFE and coupling rows at coupling.
    /// Why:
    ///     A stream with channel configuration 0 and no PCE (or raw access units with no configuration)
    ///     declares no element map;
    ///     its first frame's elements define the layout.
    ///     Matching a standard sequence lets common stereo or 5.1 streams get the correct
    ///     speaker order instead of treating every element as front.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // static discoveredLayout(rows: Tag[]): Tag[] {
    /// //   for (const cc of [1,2,3,4,5,6,7]) {
    /// //     const std = defaultLayout(cc, false);
    /// //     if (std?.length === rows.length && sameElementTypes(std, rows)) return rows.map((r, i) => ({ ...r, pos: std[i].pos }));
    /// //   }
    /// //   return rows.map(r => ({ ...r, pos: r.syn_ele === TYPE_LFE ? POS_LFE : r.syn_ele === TYPE_CCE ? POS_CC : POS_FRONT }));
    /// // }
    /// ```
    pub(super) fn discovered_layout(rows: Vec<Tag>) -> Vec<Tag> {
        // What: `for cc in [1u8, 2, 3, 4, 5, 6, 7]` tries the seven classic channel
        // configurations in order.
        // Why: A discovered element sequence is compared with each standard layout's
        // element-type pattern to find its speaker positions.
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const cc of [1, 2, 3, 4, 5, 6, 7]) { ... }
        // ```
        for cc in [1u8, 2, 3, 4, 5, 6, 7] {
            // What: `if let Some(std_rows) = layout::default_layout(cc, false)` obtains the
            // standard rows for `cc` when that configuration exists, and the `&&` chain also
            // requires the same row count and the same element-type order.
            // Why: Only a full pattern match may supply positions; a shorter or different
            // sequence falls through to the generic placement below.
            // Gotcha: `if let ... && condition` is a let-chain: the binding is available to the
            // conditions that follow and `std_rows` lives through the block.
            // In TS you'd write (pseudocode):
            // ```ts
            // const stdRows = defaultLayout(cc, false);
            // if (stdRows && stdRows.length === rows.length && sameElementTypes(stdRows, rows)) { ... }
            // ```
            if let Some(std_rows) = layout::default_layout(cc, false)
                && std_rows.len() == rows.len()
                && same_element_types(&std_rows, &rows)
            {
                // What: `std_rows.iter().zip(&rows).map(adopt_standard_position).collect()`
                // walks both row lists in lockstep, calls the named function
                // `adopt_standard_position` for each pair and collects the returned rows into
                // one `Vec<Tag>`.
                // Why: Collecting from `map` lets the compiler size the vector once and keeps the
                // per-row conversion in a straight-line loop without a heap push per row, the
                // same shape the upstream decoder uses; no closure is needed because the function
                // path names the operation.
                // In TS you'd write (pseudocode):
                // ```ts
                // return Array.from(stdRows, (standard, i) => adoptStandardPosition([standard, rows[i]]));
                // ```
                return std_rows
                    .iter()
                    .zip(&rows)
                    .map(adopt_standard_position)
                    .collect();
            }
        }
        // What: `rows.into_iter().map(place_discovered_row).collect()` consumes the discovered
        // rows, calls the named function `place_discovered_row` for each and collects the
        // positioned rows.
        // Why: This is the fallback for a sequence that matched no standard config:
        // LFE rows become `POS_LFE`, coupling rows `POS_CC`, and everything else `POS_FRONT`.
        // `map`/`collect` avoids a `push` loop; the function path carries all the logic.
        // In TS you'd write (pseudocode):
        // ```ts
        // return Array.from(rows, placeDiscoveredRow);
        // ```
        return rows.into_iter().map(place_discovered_row).collect();
    }

    /// What:
    ///     `ps_on()` reports whether this stream uses Parametric Stereo:
    ///     `ps_state` is `Some(true)`.
    /// Why:
    ///     `OutputConfig::configure` asks it to emit a second output channel for each SCE,
    ///     and the SBR stage asks it to decode the PS side information.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // psOn(): boolean { return this.psState === true; }
    /// ```
    pub(crate) fn ps_on(&self) -> bool {
        // What: `return self.ps_state == Some(true);` compares the `Option<bool>` state with
        // the present `true` variant, giving `false` for `Some(false)` and `None`.
        // Why: Only an explicit on state turns on two-channel Parametric Stereo output.
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.psState === true;
        // ```
        return self.ps_state == Some(true);
    }

    /// What:
    ///     `output_configure(map)` replaces the decoder's current `OutputConfig` with one built
    ///     from `map` and the current PS flag,
    ///     clears the discovery list,
    ///     and allocates an `Element` in every `[type][instance]` slot the layout marked as needed
    ///     that does not already have one.
    /// Why:
    ///     Initial setup,
    ///     an in-band PCE,
    ///     a layout change and a mono/stereo mis-tag correction all call this one method,
    ///     so every layout change also keeps the element table allocated exactly where the new output channels point.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // outputConfigure(map: Tag[]): void {
    /// //   this.oc = OutputConfig.configure(map, this.psOn());
    /// //   this.discovery = undefined;
    /// //   for (let ty = 0; ty < 4; ty++) for (let iid = 0; iid < 16; iid++)
    /// //     if (this.oc.allocated[ty][iid] && !this.elements[ty][iid]) this.elements[ty][iid] = new Element(this.syntax.aot);
    /// // }
    /// ```
    pub(super) fn output_configure(
        &mut self,
        map: Vec<Tag>,
    ) {
        // What: `self.oc = OutputConfig::configure(map, self.ps_on())` replaces the layout
        // with a freshly configured one; `self.ps_on()` passes the current PS flag by value.
        // Why: The new map decides output order, which tags map to instances and which slots
        // need elements.
        // In TS you'd write (pseudocode):
        // ```ts
        // this.oc = OutputConfig.configure(map, this.psOn());
        // ```
        self.oc = OutputConfig::configure(map, self.ps_on());
        // What: `self.discovery = None` clears the arrival-order list.
        // Why: Once a layout is fixed, `get_che` must route by the fixed map instead of
        // continuing to collect new element rows.
        // In TS you'd write (pseudocode):
        // ```ts
        // this.discovery = undefined;
        // ```
        self.discovery = None;
        // What: `for ty in 0..4` and `for iid in 0..16` walk the whole element table.
        // Why: Every allocated slot must have a live `Element` before the first frame tries
        // to parse into it.
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let ty = 0; ty < 4; ty++) for (let iid = 0; iid < 16; iid++) { ... }
        // ```
        for ty in 0..4 {
            for iid in 0..16 {
                // What: `if self.oc.allocated[ty][iid] && self.elements[ty][iid].is_none()` tests
                // that the new layout needs this slot and it is currently empty;
                // `Some(Box::new(Element::new(self.syntax.aot)))` allocates one on the heap
                // and wraps it as the present variant.
                // Why: Allocating lazily on layout change keeps state for unused elements absent,
                // and `Box` keeps the large channel buffers out of the table itself.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (this.oc.allocated[ty][iid] && !this.elements[ty][iid]) this.elements[ty][iid] = new Element(this.syntax.aot);
                // ```
                if self.oc.allocated[ty][iid] && self.elements[ty][iid].is_none() {
                    self.elements[ty][iid] = Some(Box::new(Element::new(self.syntax.aot)));
                }
            }
        }
    }

    /// What:
    ///     `saw_sbr()` reports whether any fill element carried an SBR payload in a decoded frame,
    ///     which is how implicit HE-AAC for a stream without explicit SBR signalling is detected.
    /// Why:
    ///     The caller checks this after decoding to know whether a low-delay rewind is still safe
    ///     and whether the stream turned out to be high efficiency.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // sawSbr(): boolean { return this.sawSbr; }
    /// ```
    #[must_use]
    pub fn saw_sbr(&self) -> bool {
        // What: `return self.saw_sbr;` copies the boolean flag out of the borrowed decoder.
        // Why: `decode_extension_payload` sets the flag when it reads an SBR fill type.
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.sawSbr;
        // ```
        return self.saw_sbr;
    }

    /// What:
    ///     `channels()` returns the number of output channels in the decoder's current layout.
    /// Why:
    ///     Callers and the extension payload reader ask it to size output and to decide
    ///     whether a mono stream should turn on implicit Parametric Stereo.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // channels(): number { return this.oc.channels(); }
    /// ```
    #[must_use]
    pub fn channels(&self) -> usize {
        // What: `return self.oc.channels();` asks the current output configuration for
        // `outputs.len()` and returns that count.
        // Why: The output configuration is the single owner of the output channel list.
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.oc.channels();
        // ```
        return self.oc.channels();
    }

    /// What:
    ///     `instance(ty, iid)` checks whether element slot `[ty][iid]` is occupied
    ///     and returns `(ty, iid)` as a pair when it is,
    ///     or `None` when it is empty.
    /// Why:
    ///     `get_che` and `hit` need a slot only if an element was allocated there;
    ///     returning the pair lets the caller index the table again without recomputing the slot.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // instance(ty: number, iid: number): [number, number] | undefined {
    /// //   return this.elements[ty][iid] ? [ty, iid] : undefined;
    /// // }
    /// ```
    fn instance(
        &self,
        ty: u8,
        iid: u8,
    ) -> Option<(usize, usize)> {
        // What: `(t, i)` casts the element type and instance index from `u8` to `usize`
        // so they can index the nested vectors; `as` is a narrowing/widening cast here.
        // Why: Rust vectors index with `usize`; the values come from 4-bit fields and are small.
        // In TS you'd write (pseudocode):
        // ```ts
        // const t = ty, i = iid;
        // ```
        let (t, i) = (ty as usize, iid as usize);
        // What: `if self.elements[t][i].is_some()` tests whether this slot holds a boxed element.
        // Why: An absent slot cannot receive a frame element, so routing must return `None`.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.elements[t][i] !== undefined) { ... } else { ... }
        // ```
        if self.elements[t][i].is_some() {
            // What: `return Some((t, i));` wraps the pair in the present `Option` variant.
            // Why: The caller receives the exact `[type][instance]` table coordinates.
            // In TS you'd write (pseudocode):
            // ```ts
            // return [t, i];
            // ```
            return Some((t, i));
        } else {
            // What: `return None;` reports that no element is allocated at this slot.
            // Why: `get_che` turns `None` into an invalid-frame error.
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
    }

    /// `ff_aac_get_che`:
    /// route an element (type,
    /// tag) to its instance.
    /// What:
    ///     `get_che(ty, tag)` returns the `(table type, dense instance)` slot for an incoming
    ///     element of type `ty` and 4-bit tag `tag`,
    /// or `None` if no slot matches.
    ///     Four states choose the route:
    ///     while the layout is being discovered it records the new tag and allocates its slot;
    ///     with channel configuration 0 it looks the tag up in the PCE-built map;
    ///     for numbered configurations it first corrects the common mono/CPE and stereo/SCE mismatches,
    ///     then falls through FFmpeg's cascade of positional fallback rules;
    ///     and successful routes increment `tags_mapped`.
    /// Why:
    ///     AAC encoders and container headers occasionally disagree about tags or element order.
    ///     FFmpeg's `ff_aac_get_che` accepts those streams by matching elements to the declared
    ///     channel configuration by arrival order;
    /// copying that cascade makes those files play the same channels with the same audio.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // getChe(ty: number, tag: number): [number, number] | undefined {
    /// //   if (this.discovery) { /* add a Tag row and instance for a new tag; return instance(ty, iid) */ }
    /// //   if (this.chanConfig === 0) return instance(ty, this.oc.tagToInstance[ty][tag]);
    /// //   if (this.tagsMapped === 0 && ty === TYPE_CPE && this.chanConfig === 1) { /* mono CPE -> stereo */ }
    /// //   if (this.tagsMapped === 0 && ty === TYPE_SCE && this.chanConfig === 2) { /* stereo SCEs -> two fronts */ }
    /// //   const cc = this.chanConfig, tm = this.tagsMapped;
    /// //   const level = ({14:0, 13:1, 12:2, 7:2, 11:3, 6:4, 5:5, 4:6, 3:7, 2:7, 1:8})[cc] ?? 9;
    /// //   if (level <= 0 && ...) return this.hit(ty, tag);
    /// //   /* levels 1 through 8 */
    /// //   return undefined;
    /// // }
    /// ```
    pub(super) fn get_che(
        &mut self,
        ty: u8,
        tag: u8,
    ) -> Option<(usize, usize)> {
        // What: `if let Some(rows) = self.discovery.as_mut()` tests whether layout discovery is
        // still active and borrows its growing row list mutably as `rows`.
        // Why: While discovering, every new tag adds a row and an instance;
        // once `output_configure` clears `discovery`, routing uses the fixed map below.
        // Gotcha: `as_mut()` on `Option<Vec<Tag>>` gives `Option<&mut Vec<Tag>>`
        // without moving the vector out of `self`.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.discovery) { const rows = this.discovery; ... }
        // ```
        if let Some(rows) = self.discovery.as_mut() {
            // What: `t` is the element type as a `usize` table row index.
            // Why: The element table and tag-to-instance map are indexed by numeric type.
            let t = ty as usize;
            // What: `if self.oc.tag_to_instance[t][tag as usize].is_none()` checks whether
            // this tag of this type has been seen in discovery yet.
            // Why: A repeated tag must reuse its earlier instance and not add a second row.
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.oc.tagToInstance[t][tag] === undefined) { ... }
            // ```
            if self.oc.tag_to_instance[t][tag as usize].is_none() {
                // What: `iid` counts the existing discovery rows with the same element type;
                // it becomes the new dense instance index for this tag.
                // Why: Instances of one type are numbered 0, 1, ... in arrival order,
                // which is what the layout map will use.
                // In TS you'd write (pseudocode):
                // ```ts
                // let iid = rows.filter(r => r.syn_ele === ty).length;
                // ```
                let mut iid = 0u8;
                for row in rows.iter() {
                    if row.syn_ele == ty {
                        iid += 1;
                    }
                }
                // What: `rows.push(Tag { syn_ele: ty, id: tag, pos: layout::POS_FRONT })`
                // appends the element's arrival row, initially in the front group.
                // Why: The row list is what `discovered_layout` later matches against standard
                // configurations and repositions.
                // In TS you'd write (pseudocode):
                // ```ts
                // rows.push({ syn_ele: ty, id: tag, pos: POS_FRONT });
                // ```
                rows.push(Tag {
                    syn_ele: ty,
                    id: tag,
                    pos: layout::POS_FRONT,
                });
                // What: `self.oc.tag_to_instance[t][tag as usize] = Some(iid)`
                // records the tag's dense instance for later frames and repeated elements.
                // Why: Discovery routes each tag by this map from then on.
                self.oc.tag_to_instance[t][tag as usize] = Some(iid);
                // What: `if self.elements[t][iid as usize].is_none()` checks the slot is empty;
                // `self.elements[t][iid as usize] = Some(Box::new(Element::new(self.syntax.aot)))`
                // allocates a fresh element state sized for this audio object type.
                // Why: The new element needs buffers before the frame parser writes into it.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!this.elements[t][iid]) this.elements[t][iid] = new Element(this.syntax.aot);
                // ```
                if self.elements[t][iid as usize].is_none() {
                    self.elements[t][iid as usize] = Some(Box::new(Element::new(self.syntax.aot)));
                }
            }
            // What: `let iid = self.oc.tag_to_instance[t][tag as usize]?;` reads the tag's
            // instance and uses `?` to return `None` if the map somehow has no entry;
            // then `return self.instance(ty, iid)` returns the occupied table slot or `None`.
            // Why: The element was just ensured above, so this returns its table coordinates.
            // Gotcha: `?` on `Option` returns early from the whole function with `None`.
            // In TS you'd write (pseudocode):
            // ```ts
            // const iid = this.oc.tagToInstance[t][tag]!;
            // return this.instance(ty, iid);
            // ```
            let iid = self.oc.tag_to_instance[t][tag as usize]?;
            return self.instance(ty, iid);
        }
        // What: `if self.chan_config == 0` handles a PCE-routed stream whose layout is fixed.
        // Why: Channel configuration 0 has no fallback cascade; its map was built from the PCE,
        // so the tag must exist there.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.chanConfig === 0) { const iid = this.oc.tagToInstance[ty][tag]; return iid === undefined ? undefined : this.instance(ty, iid); }
        // ```
        if self.chan_config == 0 {
            // What: `let iid = self.oc.tag_to_instance[ty as usize][tag as usize]?;` looks up the
            // tag and returns `None` early for an unknown tag; the next line asks whether that
            // instance slot is allocated.
            // Why: A PCE stream may omit a coupling-only tag; routing refuses an element the
            // layout does not include.
            // In TS you'd write (pseudocode):
            // ```ts
            // const iid = this.oc.tagToInstance[ty][tag]; if (iid === undefined) return undefined;
            // return this.instance(ty, iid);
            // ```
            let iid = self.oc.tag_to_instance[ty as usize][tag as usize]?;
            return self.instance(ty, iid);
        }
        // What: `if self.tags_mapped == 0 && ty == TYPE_CPE && self.chan_config == 1`
        // detects a stream declared as one mono channel whose first element is actually a CPE.
        // Why: Some mono-tagged streams carry stereo; reconfiguring to configuration 2 decodes
        // the pair so the second channel is not lost.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.tagsMapped === 0 && ty === TYPE_CPE && this.chanConfig === 1) { ... }
        // ```
        if self.tags_mapped == 0 && ty == TYPE_CPE && self.chan_config == 1 {
            // Mono configuration carrying a CPE: decode as stereo.
            // Cannot fail: channel configuration 2 always has a default layout.
            // What: `self.output_configure(layout::default_layout(2, false).unwrap())`
            // builds the stereo layout from configuration 2's default rows (`unwrap` is safe
            // because configuration 2 exists), updates `chan_config = 2` and sets
            // `ps_state = Some(false)` so Parametric Stereo does not turn the stereo pair into
            // something else.
            // Why: The CPE supplies both stereo channels; the corrected configuration routes
            // them as left and right front outputs.
            // Gotcha: `.unwrap()` panics on `None`; this is the "Cannot fail" note above it.
            // In TS you'd write (pseudocode):
            // ```ts
            // this.outputConfigure(defaultLayout(2, false)!); this.chanConfig = 2; this.psState = false;
            // ```
            self.output_configure(layout::default_layout(2, false).unwrap());
            self.chan_config = 2;
            self.ps_state = Some(false);
        }
        // What: `if self.tags_mapped == 0 && ty == TYPE_SCE && self.chan_config == 2`
        // detects a stream declared as stereo whose first element is a single channel.
        // Why: Some stereo-tagged streams encode two separate front SCEs;
        // replacing the layout with two front SCEs keeps both channels.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.tagsMapped === 0 && ty === TYPE_SCE && this.chanConfig === 2) { ... }
        // ```
        if self.tags_mapped == 0 && ty == TYPE_SCE && self.chan_config == 2 {
            // Stereo configuration carrying SCEs: two front SCEs.
            // What: `self.output_configure(vec![...])` installs a two-row layout of
            // SCE tag 0 and SCE tag 1, both in `POS_FRONT`;
            // if SBR was already on (`sbr_state == Some(true)`), `ps_state` is cleared to `None`
            // so the two SCEs are not read as Parametric Stereo.
            // Why: Two front single channels form ordinary left and right without PS.
            // In TS you'd write (pseudocode):
            // ```ts
            // this.outputConfigure([{ syn_ele: TYPE_SCE, id: 0, pos: POS_FRONT }, { syn_ele: TYPE_SCE, id: 1, pos: POS_FRONT }]);
            // if (this.sbrState === true) this.psState = undefined;
            // ```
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
        // What: `cc` and `tm` copy the channel configuration and the number of elements
        // routed so far in this frame into locals.
        // Why: Each fallback condition compares against these fixed values below.
        // In TS you'd write (pseudocode):
        // ```ts
        // const cc = this.chanConfig; const tm = this.tagsMapped;
        // ```
        let cc = self.chan_config;
        let tm = self.tags_mapped;

        // The fall-through cascade of the reference's switch on chan_config.
        // What: `level` maps a channel configuration number to the first cascade case
        // that configuration enters: 14 to 0, 13 to 1, 12 and 7 to 2, 11 to 3,
        // 6 to 4, 5 to 5, 4 to 6, 3 and 2 to 7, 1 to 8, anything else to 9.
        // Why: FFmpeg writes a C `switch` whose cases fall through, so configuration 14 runs
        // every case, 13 runs all but case 0, and so on; a numeric threshold
        // (`level <= case_number`) reproduces that fall-through without duplicating code.
        // In TS you'd write (pseudocode):
        // ```ts
        // const level = ({14:0, 13:1, 12:2, 7:2, 11:3, 6:4, 5:5, 4:6, 3:7, 2:7, 1:8})[cc] ?? 9;
        // ```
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
        // What: Case 0 (config 14 only, and earlier configs by fall-through):
        // when more than two elements have been mapped (`tm > 2`) and the incoming element
        // is a CPE with tag below 3 or an LFE with tag 0, route it directly by its own tag.
        // Why: A high-channel layout such as 7.1 or 22.2 may have extra elements after the first
        // two; a known tag inside the declared ranges maps straight to its instance.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (level <= 0 && tm > 2 && ((ty === TYPE_CPE && tag < 3) || (ty === TYPE_LFE && tag < 1))) return this.hit(ty, tag);
        // ```
        if level <= 0 && tm > 2 && ((ty == TYPE_CPE && tag < 3) || (ty == TYPE_LFE && tag < 1)) {
            // What: `return self.hit(ty as usize, tag as usize)` counts the element and
            // returns its slot, using the bitstream tag as the instance index.
            // Why: In these layouts the tags are dense enough to be the instance numbers,
            // and `hit` also advances `tags_mapped` so later fallback positions stay aligned.
            // In TS you'd write (pseudocode):
            // ```ts
            // return this.hit(ty, tag);
            // ```
            return self.hit(ty as usize, tag as usize);
        }
        // What: Case 1 (config 13 and 14): when more than three elements are mapped and
        // the incoming CPE tag is below 8, SCE tag below 6, or LFE tag below 2,
        // route directly by its tag.
        // Why: Configuration 13's 22.2 layout has many elements; these tag ranges are its
        // legal tags, so a matching element is placed at the tag's own slot.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (level <= 1 && tm > 3 && ((ty === TYPE_CPE && tag < 8) || (ty === TYPE_SCE && tag < 6) || (ty === TYPE_LFE && tag < 2))) return this.hit(ty, tag);
        // ```
        if level <= 1
            && tm > 3
            && ((ty == TYPE_CPE && tag < 8)
                || (ty == TYPE_SCE && tag < 6)
                || (ty == TYPE_LFE && tag < 2))
        {
            return self.hit(ty as usize, tag as usize);
        }
        // What: Case 2 (configs 12 and 7 and higher): after three mapped elements,
        // a CPE goes to instance 2.
        // Why: Configuration 12 or 7 expects a third channel pair as its fourth element
        // even if the encoder wrote a different tag.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (level <= 2 && tm === 3 && ty === TYPE_CPE) return this.hit(TYPE_CPE, 2);
        // ```
        if level <= 2 && tm == 3 && ty == TYPE_CPE {
            return self.hit(TYPE_CPE as usize, 2);
        }
        // What: Case 3 (config 11): after three mapped elements, an SCE goes to SCE instance 1.
        // Why: Configuration 11's fourth element is a back single channel; a mis-tagged SCE
        // still belongs there.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (level <= 3 && tm === 3 && ty === TYPE_SCE) return this.hit(TYPE_SCE, 1);
        // ```
        if level <= 3 && tm == 3 && ty == TYPE_SCE {
            return self.hit(TYPE_SCE as usize, 1);
        }
        // What: Case 4 (config 6 and higher): when this is the expected last element
        // (`tm + 1 == tags_per_channel_config(cc)`) and it is LFE or SCE,
        // route it as LFE instance 0.
        // Why: Configuration 6 (5.1) ends with one LFE; an encoder that tags the last
        // element as SCE still means that low-frequency channel.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (level <= 4 && tm + 1 === tagsPerChannelConfig(cc) && (ty === TYPE_LFE || ty === TYPE_SCE)) return this.hit(TYPE_LFE, 0);
        // ```
        if level <= 4 && tm + 1 == tags_per_channel_config(cc) && (ty == TYPE_LFE || ty == TYPE_SCE)
        {
            return self.hit(TYPE_LFE as usize, 0);
        }
        // What: Case 5 (config 5 and higher): after two mapped elements, a CPE goes to CPE instance 1.
        // Why: Configuration 5's third element is the back CPE.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (level <= 5 && tm === 2 && ty === TYPE_CPE) return this.hit(TYPE_CPE, 1);
        // ```
        if level <= 5 && tm == 2 && ty == TYPE_CPE {
            return self.hit(TYPE_CPE as usize, 1);
        }
        // What: Case 6 (config 4 and higher) has two fallbacks:
        // if the last expected element is LFE or SCE, route it as SCE instance 1;
        // or in configuration 4 after two mapped elements, route an SCE as SCE instance 1.
        // Why: Configuration 4's third element is a back SCE; either its LFE-tagged last
        // element or a plain SCE at that position is that back channel.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (level <= 6) {
        //   if (tm + 1 === tagsPerChannelConfig(cc) && (ty === TYPE_LFE || ty === TYPE_SCE)) return this.hit(TYPE_SCE, 1);
        //   if (tm === 2 && cc === 4 && ty === TYPE_SCE) return this.hit(TYPE_SCE, 1);
        // }
        // ```
        if level <= 6 {
            if tm + 1 == tags_per_channel_config(cc) && (ty == TYPE_LFE || ty == TYPE_SCE) {
                return self.hit(TYPE_SCE as usize, 1);
            }
            if tm == 2 && cc == 4 && ty == TYPE_SCE {
                return self.hit(TYPE_SCE as usize, 1);
            }
        }
        // What: Case 7 (configs 2 and 3 and higher):
        // a CPE at `tm == (cc != 2)` maps to CPE instance 0,
        // and in configuration 2 an SCE at `tm == 1` maps to SCE instance 1.
        // Why: Configuration 3 starts with an SCE then a front CPE;
        // stereo configuration 2 with two SCEs takes its second channel as SCE instance 1.
        // `usize::from(cc != 2)` is 0 for configuration 2 and 1 for others.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (level <= 7) {
        //   if (tm === Number(cc !== 2) && ty === TYPE_CPE) return this.hit(TYPE_CPE, 0);
        //   else if (tm === 1 && cc === 2 && ty === TYPE_SCE) return this.hit(TYPE_SCE, 1);
        // }
        // ```
        if level <= 7 {
            if tm == usize::from(cc != 2) && ty == TYPE_CPE {
                return self.hit(TYPE_CPE as usize, 0);
            } else if tm == 1 && cc == 2 && ty == TYPE_SCE {
                return self.hit(TYPE_SCE as usize, 1);
            }
        }
        // What: Case 8 (config 1 and higher): a first SCE (`tm == 0`) maps to SCE instance 0.
        // Why: Mono configuration 1's single channel is SCE instance 0;
        // every other configuration that reaches here has already mapped its first element.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (level <= 8 && tm === 0 && ty === TYPE_SCE) return this.hit(TYPE_SCE, 0);
        // ```
        if level <= 8 && tm == 0 && ty == TYPE_SCE {
            return self.hit(TYPE_SCE as usize, 0);
        }
        // What: `return None;` is the end of the cascade: no fallback rule matched.
        // Why: The frame element does not fit the declared layout, so the frame parser reports
        // an invalid channel element instead of writing into a wrong slot.
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }

    /// What:
    ///     `el(at)` returns a mutable reference to the `Element` stored at table slot `at`
    ///     (`(type, instance)`),
    ///     unwrapping the box.
    /// Why:
    ///     After `get_che` returns a slot the frame parser needs to write side information
    ///     and channel data into that element.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // el(at: [number, number]): Element { return this.elements[at[0]][at[1]]!; }
    /// ```
    pub(super) fn el(
        &mut self,
        at: (usize, usize),
    ) -> &mut Element {
        // Cannot fail: `at` comes from `get_che`, which returns only allocated slots (`instance`).
        // What: `self.elements[at.0][at.1].as_mut().unwrap()` borrows the `Option<Box<Element>>`
        // mutably, turns it into `Option<&mut Box<Element>>` and unwraps it to `&mut Element`.
        // Why: The caller writes into the element; the box is dereferenced automatically.
        // Gotcha: `.unwrap()` panics on `None`; the guarded contract is that `at` came from
        // `get_che`/`instance`, which only returns slots where `is_some()` held.
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.elements[at[0]][at[1]] as Element;
        // ```
        return self.elements[at.0][at.1].as_mut().unwrap();
    }

    /// What:
    ///     `hit(t, i)` increments the per-frame `tags_mapped` counter and returns `instance(t, i)`,
    ///     the slot for element type `t` and instance `i`.
    /// Why:
    ///     Every successful step of the routing cascade counts one more mapped element
    ///     and looks up its table slot,
    ///     so the counter and lookup cannot drift apart.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // hit(t: number, i: number): [number, number] | undefined { this.tagsMapped += 1; return this.instance(t, i); }
    /// ```
    fn hit(
        &mut self,
        t: usize,
        i: usize,
    ) -> Option<(usize, usize)> {
        // What: `self.tags_mapped += 1` counts this routed element for the current frame.
        // Why: The fallback cascade's conditions depend on how many elements arrived before.
        // In TS you'd write (pseudocode):
        // ```ts
        // this.tagsMapped += 1;
        // ```
        self.tags_mapped += 1;
        // What: `return self.instance(t as u8, i as u8);` narrows the two table indices
        // to `u8` (both are small table coordinates) and returns the slot check.
        // Why: The caller gets the element's slot or `None` when that instance is not allocated.
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.instance(t, i);
        // ```
        return self.instance(t as u8, i as u8);
    }
}

/// What:
///     `adopt_standard_position` makes one row that takes the element type and tag from the
///     discovered row and the speaker position from the standard layout row.
/// Why:
///     `discovered_layout` uses it through `.map(adopt_standard_position)` so the conversion
///     is a named function path rather than a closure or a `push` loop.
///     The argument is one `(&Tag, &Tag)` pair borrowed from the two lists,
///     and `Tag` is `Copy`,
///     so the new row owns its three bytes without cloning any heap data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // function adoptStandardPosition([standard, discovered]: [Tag, Tag]): Tag {
/// //   return { syn_ele: discovered.syn_ele, id: discovered.id, pos: standard.pos };
/// // }
/// ```
fn adopt_standard_position(standard_and_discovered: (&Tag, &Tag)) -> Tag {
    // What: `(standard, discovered)` destructures the borrowed pair into the two row references.
    // Why: The standard row supplies the speaker group and the discovered row the stream's tag.
    // Gotcha: `&Tag` is a borrowed reference, not an owned copy; the fields are read through it.
    let (standard, discovered) = standard_and_discovered;
    // What: `return Tag { syn_ele: discovered.syn_ele, id: discovered.id, pos: standard.pos };`
    // builds the positioned row and returns it to `map`.
    // Why: The layout needs the stream's own element type and tag with the standard's position.
    // In TS you'd write (pseudocode):
    // ```ts
    // return { syn_ele: discovered.syn_ele, id: discovered.id, pos: standard.pos };
    // ```
    return Tag {
        syn_ele: discovered.syn_ele,
        id: discovered.id,
        pos: standard.pos,
    };
}

/// What:
///     `place_discovered_row` turns one discovered row into a positioned row by its element type:
///     an LFE row gets `POS_LFE`,
///     a CCE row `POS_CC`,
///     and an SCE or CPE row stays `POS_FRONT`.
/// Why:
///     `discovered_layout` uses it through `.map(place_discovered_row)` when no standard configuration matches,
///     so the fallback is a named function path without a closure or a `push` loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // function placeDiscoveredRow(row: Tag): Tag {
/// //   const pos = row.syn_ele === TYPE_LFE ? POS_LFE : row.syn_ele === TYPE_CCE ? POS_CC : POS_FRONT;
/// //   return { syn_ele: row.syn_ele, id: row.id, pos };
/// // }
/// ```
fn place_discovered_row(row: Tag) -> Tag {
    // What: `pos` chooses the speaker group from the element type: LFE, coupling, or front.
    // Why: A low-frequency or coupling channel cannot be treated as a front speaker.
    // In TS you'd write (pseudocode):
    // ```ts
    // const pos = row.syn_ele === TYPE_LFE ? POS_LFE : row.syn_ele === TYPE_CCE ? POS_CC : POS_FRONT;
    // ```
    let pos = if row.syn_ele == TYPE_LFE {
        layout::POS_LFE
    } else if row.syn_ele == TYPE_CCE {
        layout::POS_CC
    } else {
        layout::POS_FRONT
    };
    // What: `return Tag { syn_ele: row.syn_ele, id: row.id, pos };` builds and returns the row.
    // Why: `OutputConfig::configure` needs one row per element with its chosen speaker group.
    // In TS you'd write (pseudocode):
    // ```ts
    // return { syn_ele: row.syn_ele, id: row.id, pos };
    // ```
    return Tag {
        syn_ele: row.syn_ele,
        id: row.id,
        pos,
    };
}

/// What:
///     `same_element_types(standard, discovered)` compares the element type of every row in two same-length lists,
///     returning `true` only if all match in order.
/// Why:
///     `discovered_layout` uses it to decide whether a discovered element sequence matches
///     a standard channel configuration;
///     only element types matter there because the standard supplies positions and the discovered rows supply tags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // function sameElementTypes(standard: Tag[], discovered: Tag[]): boolean {
/// //   return standard.every((row, i) => row.synEle === discovered[i].synEle);
/// // }
/// ```
fn same_element_types(
    standard: &[Tag],
    discovered: &[Tag],
) -> bool {
    // What: `for (a, b) in standard.iter().zip(discovered)` walks both borrowed slices in lockstep.
    // Why: Comparing only the `syn_ele` field tells whether row types line up;
    // tags and positions are deliberately ignored here.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < Math.min(standard.length, discovered.length); i++) { const a = standard[i], b = discovered[i]; ... }
    // ```
    for (a, b) in standard.iter().zip(discovered) {
        // What: `if a.syn_ele != b.syn_ele { return false; }` stops at the first differing
        // element type and reports no match.
        // Why: One different row means the standard's speaker positions do not describe
        // this stream's element sequence.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (a.syn_ele !== b.syn_ele) return false;
        // ```
        if a.syn_ele != b.syn_ele {
            return false;
        }
    }
    // What: `return true;` reports that every compared pair matched.
    // Why: The caller checked equal lengths first, so all rows matched; for shorter unequal
    // slices zip would stop early, but `discovered_layout` never calls it that way.
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return true;
}

/// What:
///     `tags_per_channel_config(c)` returns how many element tags the standard channel
///     configuration number `c` expects:
///     1 for configuration 1,
///     1 for 2,
///     2 for 3,
///     3 for 4 and 5,
///     4 for 6,
///     5 for 7 and 11 and 12 and 14,
///     16 for 13 (22.2),
///     and 0 for unused numbers.
///     The index is masked to four bits (`c & 15`) so it always addresses the sixteen-entry table.
/// Why:
///     The routing cascade compares `tm + 1` with this expected count to recognise
///     the last element of a configuration even when its element type is mis-tagged.
///     The table holds values up to 16;
///     `usize` matches the `tags_mapped` counter it is compared with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const TAGS_PER_CONFIG = [0, 1, 1, 2, 3, 3, 4, 5, 0, 0, 0, 5, 5, 16, 5, 0];
/// // function tagsPerChannelConfig(c: number): number { return TAGS_PER_CONFIG[c & 15]; }
/// ```
fn tags_per_channel_config(c: u8) -> usize {
    // What: `return [...] [c as usize & 15];` indexes a sixteen-entry array literal
    // with the low four bits of `c`.
    // Why: Channel configuration numbers are 4-bit values (0 to 15); masking keeps a stray
    // wider value from indexing past the table, and the array is small enough to live inline.
    // Gotcha: `c as usize & 15` casts before masking; `& 15` is the same as `% 16` for unsigned values.
    // In TS you'd write (pseudocode):
    // ```ts
    // return [0, 1, 1, 2, 3, 3, 4, 5, 0, 0, 0, 5, 5, 16, 5, 0][c & 15];
    // ```
    return [0, 1, 1, 2, 3, 3, 4, 5, 0, 0, 0, 5, 5, 16, 5, 0][c as usize & 15];
}

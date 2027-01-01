//! Sorting assigned channels into FFmpeg's output order.
//!
//! What:
//!     `sniff_channel_order` runs `assign_channels` for up to three height layers over front,
//!     side,
//!     back and LFE positions,
//!     sorts the records by their channel-mask bit (with the special 22.2 swap sequence),
//!     rewrites the map in output order and returns the channel mask.
//! Why:
//!     The player and FFmpeg agree on one channel order,
//!     which lets multichannel output compare sample for sample.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function sniffChannelOrder(map: Tag[]): bigint
//! ```

/// What:
///     the layout tag and position constants the sorter matches.
/// Why:
///     the module is split by role,
///     so each sibling lists the names it uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import from ./layout.ts
/// ```
use super::layout::{
    POS_BACK,
    POS_FRONT,
    POS_LFE,
    POS_SIDE,
    Tag,
};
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
use super::layout_channel_assignments::{
    E2C_ZERO,
    LAYOUT_22POINT2,
    assign_channels,
};

/// FFmpeg's `sniff_channel_order`:
/// reorders `map` (non-CC rows) into output order and returns the channel mask (0 = unknown order,
/// keep PCE order).
pub(super) fn sniff_channel_order(map: &mut [Tag]) -> u64 {
    let tags = map.len();
    let mut e2c = vec![E2C_ZERO; tags.max(1) * 2 + 8];
    let mut layout = 0u64;
    let mut i = 0usize;
    let mut n = 0usize;
    while n < 3 && i < tags {
        for pos in [POS_FRONT, POS_SIDE, POS_BACK, POS_LFE] {
            if assign_channels(&mut e2c, map, &mut layout, n, pos, &mut i).is_err() {
                return 0;
            }
        }
        n += 1;
    }
    let total = i;
    let mut order_n = i;
    if layout == LAYOUT_22POINT2 {
        e2c.swap(2, 0);
        e2c.swap(2, 1);
        e2c.swap(6, 2);
        e2c.swap(4, 3);
        e2c.swap(6, 4);
        e2c.swap(7, 6);
        e2c.swap(9, 8);
        e2c.swap(11, 10);
        e2c.swap(12, 11);
    } else {
        loop {
            let mut next_n = 0;
            for k in 1..order_n {
                if e2c[k - 1].av_position > e2c[k].av_position {
                    e2c.swap(k - 1, k);
                    next_n = k;
                }
            }
            order_n = next_n;
            if order_n == 0 {
                break;
            }
        }
    }
    for k in 0..total {
        map[k] = Tag {
            syn_ele: e2c[k].syn_ele,
            id: e2c[k].elem_id,
            pos: e2c[k].aac_position,
        };
    }
    return layout;
}

use super::layout::{
    POS_BACK,
    POS_FRONT,
    POS_LFE,
    POS_SIDE,
    Tag,
};
use super::layout_channel_assignments::{
    LAYOUT_22POINT2,
    E2C_ZERO,
    assign_channels,
};

/// FFmpeg's `sniff_channel_order`:
/// reorders `map` (non-CC rows) into output
/// order and returns the channel mask (0 = unknown order,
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

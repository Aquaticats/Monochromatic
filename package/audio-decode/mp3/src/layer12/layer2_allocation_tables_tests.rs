use super::{
    ALLOC_TABLES,
    select_table,
};

#[test]
fn table_selection_matches_iso() {
    // (kbps, channels, rate) -> table
    assert_eq!(select_table(192, 2, 44100, false), 1); // 96/ch
    assert_eq!(select_table(128, 2, 44100, false), 0); // 64/ch
    assert_eq!(select_table(64, 2, 44100, false), 2); // 32/ch
    assert_eq!(select_table(64, 2, 32000, false), 3);
    assert_eq!(select_table(48, 1, 32000, false), 3);
    assert_eq!(select_table(256, 2, 48000, false), 0); // 128/ch at 48k
    assert_eq!(select_table(160, 1, 44100, false), 1);
    assert_eq!(select_table(96, 1, 48000, false), 0);
    assert_eq!(select_table(32, 2, 24000, true), 4);
    for (t, want) in ALLOC_TABLES.iter().zip([27, 30, 8, 12, 30]) {
        assert_eq!(t.sblimit, want);
        for r in &t.rows[..t.sblimit] {
            assert_eq!(r.classes.len(), (1 << r.nbal) - 1);
        }
    }
}

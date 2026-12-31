    use super::*;

    fn order(cc: u8) -> Vec<(u8, u8, u8)> {
        return OutputConfig::configure(
            default_layout(cc, false).expect("fixture channel count has a layout"),
            false,
        )
        .outputs;
    }

    /// 5.1 (config 6):
    /// FFmpeg emits FL FR FC LFE BL BR — the CPE,
    /// then the
    /// centre SCE,
    /// the LFE,
    /// the back CPE.
    #[test]
    fn config6_is_fl_fr_fc_lfe_bl_br() {
        assert_eq!(
            order(6),
            vec![
                (TYPE_CPE, 0, 0),
                (TYPE_CPE, 0, 1),
                (TYPE_SCE, 0, 0),
                (TYPE_LFE, 0, 0),
                (TYPE_CPE, 1, 0),
                (TYPE_CPE, 1, 1)
            ]
        );
    }

    #[test]
    fn config3_is_fl_fr_fc() {
        assert_eq!(
            order(3),
            vec![(TYPE_CPE, 0, 0), (TYPE_CPE, 0, 1), (TYPE_SCE, 0, 0)]
        );
    }

    /// FATE `al22_chCfg0PCE_44`:
    /// the PCE comment `ac 04 2f` is a valid height
    /// extension (CRC 0x2f) putting the third front pair in the TOP layer.
    #[test]
    fn pce_height_extension_with_valid_crc() {
        assert_eq!(
            height_extension(&[0xAC, 0x04, 0x2F], 4),
            Some(vec![0, 0, 1, 0])
        );
        assert_eq!(
            height_extension(&[0xAC, 0x04, 0x2E], 4),
            None,
            "bad CRC ignored"
        );
        assert_eq!(height_extension(b"Encoded by", 4), None);
    }

    #[test]
    fn mono_and_stereo_are_identity() {
        assert_eq!(order(1), vec![(TYPE_SCE, 0, 0)]);
        assert_eq!(order(2), vec![(TYPE_CPE, 0, 0), (TYPE_CPE, 0, 1)]);
    }

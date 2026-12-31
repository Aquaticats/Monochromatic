use crate::config::aot;
use super::channel::MAX_PREDICTORS;
use super::Element;

    #[test]
    fn allocate_only_the_history_the_profile_reads() {
        for profile in [aot::AAC_LC, aot::AAC_MAIN, aot::AAC_LTP] {
            let element = Element::new(profile);
            for channel in element.ch {
                assert_eq!(
                    channel.ltp_state.len(),
                    if profile == aot::AAC_LTP { 3 * 1024 } else { 0 }
                );
                assert_eq!(
                    channel.pred.len(),
                    if profile == aot::AAC_MAIN {
                        MAX_PREDICTORS
                    } else {
                        0
                    }
                );
            }
        }
    }

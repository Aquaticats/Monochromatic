//! What:
//!  Unit controls for the disk-weight support and options records.
//! Why:
//!  Support words and default options are shared by the support check and its callers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(String(support)).toBe('available');
//! ```

/// Import the parent types.
use super::{
    DiskWeightOptions,
    DiskWeightSupport,
};

/// Support values render the captured literal words.
#[test]
fn renders_literal_support_words() {
    assert_eq!(DiskWeightSupport::Available.to_string(), "available");
    assert_eq!(DiskWeightSupport::Absent.to_string(), "absent");
    assert_eq!(DiskWeightSupport::Unclear.to_string(), "unclear");
}

/// Default options defer every field to process defaults.
#[test]
fn default_options_defer_to_process_defaults() {
    let options: DiskWeightOptions<'_> = DiskWeightOptions::default();
    assert!(options.environment.is_none());
    assert!(options.control_group_root.is_none());
    assert!(options.user_id.is_none());
    assert!(options.rootful.is_none());
    assert!(options.stderr.is_none());
}

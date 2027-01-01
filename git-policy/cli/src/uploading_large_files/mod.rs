//! Git LFS keeps big files on a separate server;
//! this decides when a push uploads them,
//! reads what a push would upload,
//! and runs the upload before the push starts.

pub mod deciding_when_a_push_uploads_and_reading_a_host_key_refusal;
pub mod reading_the_configuration_a_push_carries;
pub mod reading_what_a_push_would_upload;
pub mod running_the_large_file_upload_before_a_push;

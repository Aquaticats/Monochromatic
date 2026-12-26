//! What:
//!  The count of this process's own descriptors that hold one file open for writing.
//! Why:
//!  A lock that this very process has open for writing is in use,
//!  while the descriptor a judge reads the lock through is not a use of it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! ownDescriptorsOf(device, inode) // 0: this process does not write to that file
//! ```

use std::path::Path;

/// How many descriptors of this process (every thread's) hold the file with this device and inode open for writing.
/// A process that cannot be counted is not proven to hold none,
/// so the count is then the largest there is.
/// Each descriptor is read as the file the kernel has open under that number,
/// with `statx(2)` and `AT_EMPTY_PATH`,
/// so no path is walked and no file system revalidates a directory entry:
/// the count is the same on every mount type,
/// and a mount this process cannot classify (`open_file_of_a_descriptor.rs`) does not make it unknown.
/// That matters because this count is the last thing an unheld removal decides on,
/// and an unknown count keeps an abandoned lock where it is for ever,
/// which on a container's overlay filesystem is every lock.
/// The `flags:` line of the descriptor's own record is read only after that descriptor names this very file,
/// so the scan pays no extra read for the others.
/// A descriptor opened for reading alone is no holder (the judge opens the lock read-only),
/// and a descriptor whose record cannot be read is no evidence that this process uses the lock,
/// so it keeps nothing.
pub(crate) fn own_descriptors_of(
    device: u64,
    inode: u64,
) -> usize {
    let Ok(listing) = std::fs::read_dir("/proc/self/fd") else {
        return usize::MAX;
    };
    let mut count: usize = 0;
    for entry in listing.flatten() {
        let Ok(number) = entry.file_name().to_string_lossy().parse::<i32>() else {
            continue;
        };
        match monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::open_file_of_a_descriptor::opened_file_of_our_own(number) {
            Ok(opened) if opened.device == device && opened.inode == inode => {
                // Only a descriptor that names this very file has its record read.
                let record_path: String = format!("/proc/self/fdinfo/{number}");
                let record_text: Result<String, std::io::Error> =
                    crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at(
                        Path::new(record_path.as_str()),
                        monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::descriptor_record::RECORD_BYTES_AT_MOST as u64,
                    );
                if let Ok(record) = record_text
                    && monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::descriptor_record::descriptor_is_open_for_writing(
                        record.as_str(),
                    )
                {
                    count += 1;
                }
            }
            Ok(_) => {}
            // A descriptor that ended while it was being counted names nothing any more.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) if error.raw_os_error() == Some(libc::EBADF) => continue,
            Err(_) => return usize::MAX,
        }
    }
    return count;
}

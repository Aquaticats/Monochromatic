//! What:
//!  The small helpers the tests share:
//!  a private folder of one test and the pieces of one reading.
//! Why:
//!  Each test makes its own folder under the empty home's temporary folder,
//!  and comparing pieces is the same in every test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const folder = testFolder('name');
//! const pieces = piecesOf(reading);
//! ```

/// The test's public types.
use crate::{
    KeptItem,
    OutputStream,
    Reading,
};
/// The owned and borrowed paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Makes one test's folder under the test harness's private temporary folder.
/// Why:
///  Tests run in parallel in one process and must not share a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(join(tmpdir(), `wwl-${process.pid}-${name}`));
/// ```
///
/// # Errors
/// The system's error when the folder cannot be made.
pub(crate) fn test_folder(name: &str) -> std::io::Result<PathBuf> {
    let temporary: PathBuf = std::env::var_os("TMPDIR")
        .map(PathBuf::from)
        .expect("the test harness sets TMPDIR");
    let folder: PathBuf = temporary.join(format!("wwl-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&folder)?;
    return Ok(folder);
}

/// What:
///  The pieces of one reading,
///  in order,
///  dropping skipped and disk-full notices.
/// Why:
///  Most tests compare the bytes and streams of pieces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pieces = reading.items.filter((item) => item.type === 'piece').map((item) => [item.stream, item.bytes]);
/// ```
pub(crate) fn pieces_of(reading: &Reading) -> Vec<(OutputStream, Vec<u8>)> {
    let mut pieces: Vec<(OutputStream, Vec<u8>)> = Vec::new();
    for item in &reading.items {
        if let KeptItem::Piece {
            stream,
            bytes,
        } = item
        {
            pieces.push((*stream, bytes.clone()));
        }
    }
    return pieces;
}

/// What:
///  Whether a reading holds a skipped item for `skipped` bytes.
/// Why:
///  Several tests check where the skipped middle appears.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reading.items.some((item) => item.type === 'skipped' && item.skipped === bytes);
/// ```
pub(crate) fn has_skipped(
    reading: &Reading,
    skipped: u64,
) -> bool {
    return reading.items.iter().any(
        |item| return matches!(item, KeptItem::Skipped { skipped: value } if *value == skipped),
    );
}

/// What:
///  The total length of the data files in `folder`.
/// Why:
///  A test checks that disk use stays within the caller's bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sum(fs.statSync(join(folder, name)).size for name of DATA_FILES);
/// ```
///
/// # Errors
/// The system's error when a data file cannot be measured.
pub(crate) fn data_file_bytes(folder: &Path) -> std::io::Result<u64> {
    let mut total: u64 = 0;
    for name in crate::format::DATA_FILES {
        total = total.saturating_add(std::fs::metadata(folder.join(name))?.len());
    }
    return Ok(total);
}

// What:     Unit tests for the notice block model of the Licenses page.
// Why:      The page reads the 2 MB notice text through this model, so its blocks decide what the user sees.

use super::*;

// What:     Collects every row of a model over `text` as its kind and text.
fn rows_of(text: &str) -> Vec<(LicenseBlockKind, String)> {
    let blocks = NoticeBlocks::new(text);
    return (0..blocks.row_count())
        .map(|row| {
            let data = blocks.row_data(row).expect("row in range");
            return (data.kind, data.text.to_string());
        })
        .collect();
}

// What:     The model exposes the shared splitter's section, prose and preformatted blocks in file order.
// Why:      The page draws each kind differently and must get the splitter's kind and text unchanged.
#[test]
fn the_model_yields_the_split_blocks() {
    let text = "========================================\nTitle\n========================================\n\nThis invented paragraph is long enough to count as wrapped prose.\nIts second line is also long enough to count here.\nend.\n\nlibrary.one:first:1.0\nlibrary.one:second:2.0\n";
    assert_eq!(
        rows_of(text),
        [
            (LicenseBlockKind::Section, "Title".to_string()),
            (
                LicenseBlockKind::Prose,
                "This invented paragraph is long enough to count as wrapped prose. Its second line is also long enough to count here. end.".to_string()
            ),
            (
                LicenseBlockKind::Lines,
                "library.one:first:1.0\nlibrary.one:second:2.0".to_string()
            ),
        ]
    );
}

// What:     A row past the end gives nothing.
// Why:      The ListView must never read a row that is not there.
#[test]
fn row_past_the_end_is_none() {
    let blocks = NoticeBlocks::new(
        "========================================\nTitle\n========================================\n\nlibrary.one:first:1.0\n",
    );
    assert_eq!(blocks.row_count(), 2);
    assert!(blocks.row_data(2).is_none());
}

// What:     The embedded notice text splits into non-empty blocks.
// Why:      The page must read the same text `--licenses` prints, in whichever build embedded it;
//           a development build embeds one short prose note and a release build the full notices.
#[test]
fn embedded_notices_split_into_blocks() {
    let blocks = NoticeBlocks::new(NOTICES);
    assert!(blocks.row_count() >= 1);
    for row in 0..blocks.row_count() {
        let block = blocks.row_data(row).expect("a block in range");
        assert!(!block.text.trim().is_empty(), "block {row} has words");
    }
}

// What:     A sink that keeps the address of the one slice written to it.
// Why:      `--licenses` writes the notice text from the library crate; the address shows which copy of the text it read.
struct AddressSink {
    address: Option<usize>,
}

impl std::io::Write for AddressSink {
    fn write(
        &mut self,
        buffer: &[u8],
    ) -> std::io::Result<usize> {
        self.address = Some(buffer.as_ptr() as usize);
        return Ok(buffer.len());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

// What:     The text the Licenses page reads and the text `--licenses` writes are the same bytes in memory.
// Why:      A `const` text is copied into each crate that uses it, which doubled the 2 MB notices in the release binary
//           (55.5 MB became 57.8 MB when the page first read it); the `static` keeps one copy.
#[test]
fn the_page_and_the_licenses_flag_read_one_copy_of_the_notices() {
    let mut sink = AddressSink {
        address: None,
    };
    music_player::licenses::write_notices(&mut sink).expect("writing to the sink succeeds");
    assert_eq!(
        sink.address,
        Some(NOTICES.as_ptr() as usize),
        "the binary carries a second copy of the notice text"
    );
}

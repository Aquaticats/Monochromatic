//! The icon file for macOS holds only pictures that macOS still reads.
//! macOS 27 shows an app as an empty square when the large pictures are JPEG 2000,
//! which is what `png2icns` writes
//! (`doc/troubleshooting/png2icns-writes-pictures-macos-27-does-not-show.md`).

/// The first bytes of every PNG.
const PNG_START: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Bytes of a block before its picture:
/// its type and its length.
const BLOCK_HEAD: usize = 8;

/// Where the width and the height stand in a PNG.
const PNG_SIZES: std::ops::Range<usize> = 16..24;

/// The block types macOS asks for,
/// with the pixels of their square picture.
const PICTURES: [(&[u8], u32); 10] = [
    (b"icp4", 16),
    (b"icp5", 32),
    (b"ic11", 32),
    (b"ic12", 64),
    (b"ic07", 128),
    (b"ic13", 256),
    (b"ic08", 256),
    (b"ic14", 512),
    (b"ic09", 512),
    (b"ic10", 1024),
];

/// Splits an icon file into its blocks:
/// the type and the picture of each.
fn blocks_of(file: &[u8]) -> Vec<(&[u8], &[u8])> {
    let mut blocks = Vec::new();
    let mut rest = &file[BLOCK_HEAD..];
    while !rest.is_empty() {
        let length = u32::from_be_bytes(rest[4..BLOCK_HEAD].try_into().expect("a length"));
        let (block, after) = rest.split_at(usize::try_from(length).expect("the length fits"));
        blocks.push((&block[..4], &block[BLOCK_HEAD..]));
        rest = after;
    }
    return blocks;
}

#[test]
fn every_picture_of_the_mac_icon_is_a_png_of_its_size() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("asset/music-player.icns");
    let file = std::fs::read(path).expect("the icon file is there");
    let blocks = blocks_of(&file);
    let types: Vec<&[u8]> = blocks.iter().map(|block| return block.0).collect();
    let wanted: Vec<&[u8]> = PICTURES.iter().map(|picture| return picture.0).collect();
    assert_eq!(types, wanted, "the blocks of the icon file");
    for ((kind, picture), (_, pixels)) in blocks.iter().zip(PICTURES) {
        let name = String::from_utf8_lossy(kind);
        assert!(picture.starts_with(PNG_START), "{name} is no PNG");
        let sizes = [pixels.to_be_bytes(), pixels.to_be_bytes()].concat();
        assert_eq!(picture[PNG_SIZES], sizes, "{name}: width and height");
    }
}

# File details source notices

The player adapts the following files from FFmpeg n9.1 under the LGPL,
version 2.1 or later.
The version 3 or later option applies to the translations.

- `libavformat/id3v2.c`,
  copyright (c) 2003 Fabrice Bellard,
  supplies the reference for `src/id3v2.rs` and `src/id3_fields.rs`.
- `libavformat/mov.c`,
  copyright (c) 2001 Fabrice Bellard and 2009 Baptiste Coudurier,
  supplies the reference for `src/mp4_chapters.rs`.

The following source files adapt The Project Symphonia Developers' work,
copyright (c) 2019 to 2026,
under the Mozilla Public License version 2.0.

- `src/tag_values.rs` adapts the standardized field types from `symphonia-core/src/meta.rs`.
- `src/standard_tag_table.rs` adapts the standardized field kinds from `symphonia-core/src/meta.rs`
  and the APE,
  ID3,
  RIFF,
  iTunes and Vorbis comment names from `symphonia-metadata/src`.
- `src/id3v1.rs` adapts the numeric genre table from `symphonia-metadata/src/utils/id3v1.rs`.

The reference revision is `bf59f2eeb47fe2271f881ff28a7eb8f1fa32bcc1` in the project's Symphonia fork.
The complete modified files are distributed with this release's source at
`package/audio-file-facts/core-rust/src` in the repository at the release tag.
The [Mozilla Public License](LICENSES/MPL-2.0.txt) accompanies the files.

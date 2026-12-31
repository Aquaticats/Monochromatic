# FFmpeg source notices

Music Player's Rust audio library adapts the following sources from FFmpeg `n9.1`
(commit `74e4393595cf2b5857f0da925c4e0dd74ea306e5`).
The Rust translations started on 2026-12-31.
Except for `oggdec.c`,
the original FFmpeg files grant the GNU Lesser General Public License version 2.1 or later.
The port uses the version 3 or later option.

- `libavformat/matroskadec.c`,
  copyright (c) 2003-2008 The FFmpeg Project.
- `libavformat/matroska.c`,
  copyright (c) 2003-2004 The FFmpeg project.
- `libavformat/aacdec.c`,
  copyright (c) 2008 Michael Niedermayer and 2009 Robert Swain.
- `libavcodec/adts_header.c`,
  copyright (c) 2003 Fabrice Bellard and Michael Niedermayer.
- `libavformat/mp3dec.c` and `libavformat/id3v2.c`,
  copyright (c) 2003 Fabrice Bellard.
- `libavformat/oggdec.c`,
  copyright (C) 2005 Michael Ahlberg and Måns Rullgård,
  Ogg bitstream support by Luca Barbato,
  with the [original MIT permission notice](LICENSES/oggdec-MIT.txt).
- `libavformat/oggparseopus.c`,
  copyright (c) 2012 Nicolas George.
- `libavformat/aiff.c` and `libavformat/aiffdec.c`,
  copyright (c) 2006 Patrick Guimond.
- `libavformat/wavdec.c`,
  copyright (c) 2001,
  2002 Fabrice Bellard and (c) 2009 Daniel Verkamp.
- `libavformat/riffdec.c`,
  copyright (c) 2000 Fabrice Bellard.
- `libavformat/pcm.c`,
  copyright (c) 2003 Fabrice Bellard.
- `libavcodec/adpcm.c` and `libavcodec/adpcm_data.c`,
  copyright (c) 2001 to 2003 The FFmpeg project.
- `libavcodec/pcm_tablegen.h`,
  copyright (c) 2010 Reimar Döffinger.
  The G.711 A-law and mu-law conversions derive from Sun Microsystems' unrestricted `g711.c`.
- `libavcodec/pcm.c`,
  copyright (c) 2001 Fabrice Bellard.
- `libavformat/flacdec.c`,
  copyright (c) 2001 Fabrice Bellard.
- `libavcodec/flac.c`,
  copyright (c) 2009 Justin Ruggles.
- `libavcodec/flacdec.c` and `libavcodec/flacdata.c`,
  copyright (c) 2003 Alex Beregszaszi.
- `libavcodec/dct32_template.c`,
  copyright (c) 2001 and 2002 Fabrice Bellard.
  The [ARM synthesis transform](src/vendor/rusty-mp3-decoder/src/decode/synthesis/dct32.rs)
  computes four transforms together.
- `libavcodec/alac.c` and `libavcodec/alacdsp.c`,
  copyright (c) 2005 David Hammerton.
- `libavcodec/alac_data.c` and `libavcodec/alac_data.h`,
  The FFmpeg project.
- `libavcodec/flacdsp_template.c`,
  copyright (c) 2012 Mans Rullgard.

The [LGPL](LICENSES/LGPL-3.0-or-later.txt) and [GPL](LICENSES/GPL-3.0-or-later.txt) texts accompany the port.
There is no warranty,
including any implied warranty of merchantability or fitness for a particular purpose.

## Opus

The packet decoder uses the Rust port `opus1`.
The [BSD licence and original copyright notices](LICENSES/opus1-BSD-3-Clause.txt) accompany the library.
The identification header and packet parser use `oxideav-opus`.
Copyright (c) 2026 Karpelès Lab Inc.
The [MIT licence and copyright notice](LICENSES/oxideav-opus-MIT.txt) accompany the library.
The test suite uses the `opus` bindings to Xiph's C decoder as a reference.

## AAC, MP3 and Vorbis

The [local AAC decoder](src/vendor/rusty-aac-decoder/README.md) adapts `rusty_aac` 2.3.1.
It imports the decoder and tests with modified synthesis window setup and signed spectral tables.
The [local MP3 decoder](src/vendor/rusty-mp3-decoder/README.md) adapts `rusty_mp3` 1.9.0.
Both and the `rusty_vorbis` decoder are copyright 2026 Mata Network.
The [Apache License 2.0](LICENSES/mata-network-Apache-2.0.txt)
accompanies these decoders,
along with the original [math function notices](LICENSES/rusty-mp3-libm.txt)
and [Vorbis data notice](LICENSES/rusty-vorbis-NOTICE.txt).

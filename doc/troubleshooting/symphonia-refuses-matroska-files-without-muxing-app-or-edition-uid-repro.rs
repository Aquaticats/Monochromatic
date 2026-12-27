//! Probe invented WebM and Matroska fixtures with Symphonia 0.6.1 and print each result.
//!
//! Usage:
//! repro <extension|-> <file>...
//! A hyphen probes with an empty hint;
//! any other word sets that extension on the hint.

use std::env;
use std::fs::File;

use symphonia::core::formats::FormatOptions;
use symphonia::core::formats::probe::Hint;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

fn main() {
    let mut args = env::args().skip(1);
    let hint_extension = args.next().expect("usage: repro <extension|-> <file>...");

    for path in args {
        let mut hint = Hint::new();
        if hint_extension != "-" {
            hint.with_extension(&hint_extension);
        }

        let file = File::open(&path).expect("open input");
        let stream = MediaSourceStream::new(Box::new(file), Default::default());

        match symphonia::default::get_probe().probe(
            &hint,
            stream,
            FormatOptions::default(),
            MetadataOptions::default(),
        ) {
            Ok(format) => println!("{path}: OK tracks={}", format.tracks().len()),
            Err(error) => println!("{path}: {error:?}"),
        }
    }
}

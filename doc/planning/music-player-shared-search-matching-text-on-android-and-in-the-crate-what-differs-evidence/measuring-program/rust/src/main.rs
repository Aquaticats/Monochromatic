//! Measurement harness for the shared Search matching-text comparison.
//!
//! It includes exact copies of the crate's normalization sources,
//! and of the desktop scale generator,
//! so the Rust side measured here is the code that runs in the apps.
//! Only this command-line driver is added.

/// Delegates to the crate's non-spacing mark table.
#[path = "search_core_sources/non_spacing_mark.rs"]
mod non_spacing_mark;
/// Delegates to the crate's Search matcher normalization and tiers.
#[path = "search_core_sources/search_matcher.rs"]
mod search_matcher;
/// Delegates to the crate's title normalization path.
#[path = "search_core_sources/search_index_text.rs"]
mod search_index_text;
/// Delegates to the desktop's scale library generator.
#[path = "scale_library_tests.rs"]
mod scale_library_tests;

/// Imports process arguments.
use std::env;
/// Imports file creation.
use std::fs::File;
/// Imports buffered reading.
use std::io::{
    BufRead,
    BufReader,
    BufWriter,
    Write,
};

/// Imports whitespace,
/// terms and tiers from the crate's matcher.
use search_matcher::{
    is_kotlin_whitespace,
    match_tier,
    normalize_for_search,
    search_terms,
};
/// Imports title normalization from the crate.
use search_index_text::normalize_title_into;

/// Lowercase hexadecimal digits for encoding UTF-8 bytes unambiguously.
const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// Returns the hexadecimal encoding of bytes.
fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX_DIGITS[usize::from(byte >> 4)] as char);
        out.push(HEX_DIGITS[usize::from(byte & 0x0F)] as char);
    }
    return out;
}

/// Removes one trailing line feed from a record.
fn trim_newline(record: &mut Vec<u8>) {
    if record.last() == Some(&b'\n') {
        record.pop();
    }
}

/// Writes one normalized input line as two hexadecimal fields.
fn write_normalized_line(
    writer: &mut BufWriter<File>,
    name: &str,
    title_buffer: &mut String,
) {
    let untrimmed: String = normalize_for_search(name);
    title_buffer.clear();
    let _length: usize = normalize_title_into(title_buffer, name);
    writeln!(
        writer,
        "{}\t{}",
        hex_encode(untrimmed.as_bytes()),
        hex_encode(title_buffer.as_bytes())
    )
    .expect("output writes");
}

/// Writes the normalization of every line of one input file.
fn write_normalized(
    input: &str,
    output: &str,
) {
    let input_file = File::open(input).expect("input file opens");
    let mut reader = BufReader::new(input_file);
    let output_file = File::create(output).expect("output file is created");
    let mut writer = BufWriter::new(output_file);
    let mut title_buffer: String = String::new();
    let mut record: Vec<u8> = Vec::new();
    loop {
        record.clear();
        let read: usize = reader.read_until(b'\n', &mut record).expect("input reads");
        if read == 0 {
            break;
        }
        trim_newline(&mut record);
        let name: &str = std::str::from_utf8(&record).expect("input is UTF-8");
        write_normalized_line(&mut writer, name, &mut title_buffer);
    }
    writer.flush().expect("output flushes");
}

/// Writes the normalized form and Java category facts of every Unicode scalar value.
fn write_sweep(output: &str) {
    let output_file = File::create(output).expect("sweep output is created");
    let mut writer = BufWriter::new(output_file);
    let mut title_buffer: String = String::new();
    for code_point in 0..=0x10FFFFu32 {
        let Some(character) = char::from_u32(code_point) else {
            continue;
        };
        let single: String = character.to_string();
        let untrimmed: String = normalize_for_search(&single);
        title_buffer.clear();
        let _length: usize = normalize_title_into(&mut title_buffer, &single);
        writeln!(
            writer,
            "{code_point:04X}\t{}\t{}\t{}",
            hex_encode(untrimmed.as_bytes()),
            hex_encode(title_buffer.as_bytes()),
            u8::from(is_kotlin_whitespace(character))
        )
        .expect("sweep output writes");
    }
    writer.flush().expect("sweep output flushes");
}

/// Prints the normalized forms,
/// terms and tier of one probe.
fn print_probe(
    name: &str,
    query: &str,
) {
    let untrimmed: String = normalize_for_search(name);
    let mut title_buffer: String = String::new();
    let _length: usize = normalize_title_into(&mut title_buffer, name);
    let terms: Vec<String> = search_terms(query);
    let tier: Option<i32> = match_tier(&title_buffer, &terms);
    println!("untrimmed_hex={}", hex_encode(untrimmed.as_bytes()));
    println!("title_hex={}", hex_encode(title_buffer.as_bytes()));
    let mut encoded_terms: Vec<String> = Vec::with_capacity(terms.len());
    for term in &terms {
        encoded_terms.push(hex_encode(term.as_bytes()));
    }
    println!("terms_hex={}", encoded_terms.join(","));
    if let Some(value) = tier {
        println!("tier={value}");
    } else {
        println!("tier=none");
    }
}

/// Runs one command of the measurement harness.
fn main() {
    let args: Vec<String> = env::args().collect();
    let Some(command) = args.get(1).map(String::as_str) else {
        panic!("usage: harness <command> [arguments]");
    };
    match command {
        "environment" => {
            let (major, minor, patch) = unicode_normalization::UNICODE_VERSION;
            println!("UNICODE_NORMALIZATION_CRATE_VERSION {major}.{minor}.{patch}");
        }
        "generate-names" => {
            let output = args.get(2).expect("output path");
            let library = scale_library_tests::build_library(1000, 1000);
            let file = File::create(output).expect("names file is created");
            let mut writer = BufWriter::new(file);
            for name in &library.names {
                writeln!(writer, "{name}").expect("name writes");
            }
            writer.flush().expect("names flush");
            println!("GENERATED_NAMES {}", library.names.len());
        }
        "normalize" => {
            let input = args.get(2).expect("input path");
            let output = args.get(3).expect("output path");
            write_normalized(input, output);
        }
        "sweep" => {
            let output = args.get(2).expect("output path");
            write_sweep(output);
        }
        "probe" => {
            let name = args.get(2).expect("name");
            let query = args.get(3).expect("query");
            print_probe(name, query);
        }
        other => panic!("unknown command {other}"),
    }
}

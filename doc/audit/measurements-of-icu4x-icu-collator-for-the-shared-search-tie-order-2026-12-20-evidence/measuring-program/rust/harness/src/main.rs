//! Measurement harness for the shared Search tie-order collator round.

use std::collections::HashSet;
use std::env;
use std::fs::File;
use std::hint::black_box;
use std::io::BufReader;
use std::io::BufWriter;
use std::io::Write;
use std::time::Instant;

use icu_collator::Collator;
use icu_collator::CollatorBorrowed;
use icu_collator::CollatorPreferences;
use icu_collator::options::CollatorOptions;
use icu_collator::options::Strength;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

#[path = "scale_library_tests.rs"]
mod scale_library_tests;

#[derive(Clone, Copy)]
enum Arm {
    Icu,
    Desktop,
}

fn parse_arm(text: &str) -> Arm {
    match text {
        "icu" => Arm::Icu,
        "desktop" => Arm::Desktop,
        other => panic!("unknown arm {other}"),
    }
}

fn read_names(path: &str) -> Vec<String> {
    let file = File::open(path).expect("names file opens");
    let reader = BufReader::new(file);
    let mut names = Vec::new();
    for line in std::io::BufRead::lines(reader) {
        names.push(line.expect("name line reads"));
    }
    return names;
}

fn read_hard_cases(path: &str) -> Vec<(String, String)> {
    let text = std::fs::read_to_string(path).expect("hard cases read");
    let mut cases = Vec::new();
    let mut labels = HashSet::new();
    let mut names = HashSet::new();
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        assert!(parts.len() >= 2, "hard case line lacks a tab: {line:?}");
        let label = parts[0].to_string();
        let name = parts[1].to_string();
        assert!(labels.insert(label.clone()), "duplicate hard case label {label}");
        assert!(names.insert(name.clone()), "duplicate hard case name {name:?}");
        cases.push((label, name));
    }
    return cases;
}

fn escape_name(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        match ch {
            ' ' => out.push_str("\\u{20}"),
            '\t' => out.push_str("\\t"),
            c if c.is_ascii_graphic() => out.push(c),
            c => out.push_str(&format!("\\u{{{:X}}}", c as u32)),
        }
    }
    return out;
}

//region Candidate and desktop key functions

fn make_icu_collator() -> CollatorBorrowed<'static> {
    let mut options = CollatorOptions::default();
    options.strength = Some(Strength::Primary);
    return Collator::try_new(CollatorPreferences::default(), options).expect("root collator builds");
}

fn make_keys_icu(collator: &CollatorBorrowed<'static>, names: &[String]) -> Vec<Vec<u8>> {
    let mut keys = Vec::with_capacity(names.len());
    for name in names {
        let mut key = Vec::new();
        collator
            .write_sort_key_to(name, &mut key)
            .expect("Vec sink is infallible");
        keys.push(key);
    }
    return keys;
}

fn desktop_collation_key(text: &str) -> String {
    let lowered = text.to_lowercase();
    let mut stripped = String::new();
    for character in lowered.nfd() {
        if !is_combining_mark(character) {
            stripped.push(character);
        }
    }
    return stripped;
}

fn make_keys_desktop(names: &[String]) -> Vec<String> {
    let mut keys = Vec::with_capacity(names.len());
    for name in names {
        keys.push(desktop_collation_key(name));
    }
    return keys;
}

//endregion

//region Checksums

fn checksum_keys_icu(keys: &[Vec<u8>]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut total: u64 = 0;
    for key in keys {
        total += key.len() as u64;
        for byte in key {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    return hash ^ total;
}

fn checksum_keys_desktop(keys: &[String]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut total: u64 = 0;
    for key in keys {
        total += key.len() as u64;
        for byte in key.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    return hash ^ total;
}

fn checksum_order(order: &[u32]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for index in order {
        hash ^= u64::from(*index);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    return hash;
}

//endregion

//region Sorting

fn sort_icu(collator: &CollatorBorrowed<'static>, names: &[String]) -> Vec<u32> {
    let keys = make_keys_icu(collator, names);
    let mut order: Vec<u32> = (0..names.len() as u32).collect();
    order.sort_unstable_by(|left, right| {
        let left_index = *left as usize;
        let right_index = *right as usize;
        return keys[left_index]
            .cmp(&keys[right_index])
            .then_with(|| names[left_index].cmp(&names[right_index]))
            .then_with(|| left.cmp(right));
    });
    return order;
}

fn sort_desktop(names: &[String]) -> Vec<u32> {
    let keys = make_keys_desktop(names);
    let mut order: Vec<u32> = (0..names.len() as u32).collect();
    order.sort_unstable_by(|left, right| {
        let left_index = *left as usize;
        let right_index = *right as usize;
        return keys[left_index]
            .cmp(&keys[right_index])
            .then_with(|| names[left_index].cmp(&names[right_index]))
            .then_with(|| left.cmp(right));
    });
    return order;
}

//endregion

//region Timing commands

fn run_keygen(arm: Arm, names: &[String], round: u32) {
    let arm_name = match arm {
        Arm::Icu => "icu",
        Arm::Desktop => "desktop",
    };
    let warm_len = names.len().min(10_000);
    let warm = &names[..warm_len];
    match arm {
        Arm::Icu => {
            let collator = make_icu_collator();
            {
                let warm_keys = make_keys_icu(&collator, warm);
                black_box(&warm_keys);
            }
            let start = Instant::now();
            let keys = make_keys_icu(&collator, names);
            let elapsed = start.elapsed().as_nanos();
            let value = checksum_keys_icu(&keys);
            black_box(&keys);
            drop(keys);
            println!(
                "TIMING arm={arm_name} task=keygen names={} round={round} elapsed_ns={elapsed} value={value}",
                names.len()
            );
        }
        Arm::Desktop => {
            {
                let warm_keys = make_keys_desktop(warm);
                black_box(&warm_keys);
            }
            let start = Instant::now();
            let keys = make_keys_desktop(names);
            let elapsed = start.elapsed().as_nanos();
            let value = checksum_keys_desktop(&keys);
            black_box(&keys);
            drop(keys);
            println!(
                "TIMING arm={arm_name} task=keygen names={} round={round} elapsed_ns={elapsed} value={value}",
                names.len()
            );
        }
    }
}

fn run_sort(arm: Arm, names: &[String], n: usize, repeats: u32, round: u32) {
    let arm_name = match arm {
        Arm::Icu => "icu",
        Arm::Desktop => "desktop",
    };
    assert!(n <= names.len());
    let slice = &names[..n];
    let warm_repeats = if repeats > 10 { 20 } else { 1 };
    let mut total_ns: u128 = 0;
    let mut last_order: Vec<u32> = Vec::new();
    match arm {
        Arm::Icu => {
            let collator = make_icu_collator();
            for _ in 0..warm_repeats {
                let order = sort_icu(&collator, slice);
                black_box(&order);
            }
            for _ in 0..repeats {
                let start = Instant::now();
                let order = sort_icu(&collator, slice);
                total_ns += start.elapsed().as_nanos();
                last_order = order;
            }
        }
        Arm::Desktop => {
            for _ in 0..warm_repeats {
                let order = sort_desktop(slice);
                black_box(&order);
            }
            for _ in 0..repeats {
                let start = Instant::now();
                let order = sort_desktop(slice);
                total_ns += start.elapsed().as_nanos();
                last_order = order;
            }
        }
    }
    let value = checksum_order(&last_order);
    black_box(&last_order);
    let elapsed_ns = total_ns / u128::from(repeats);
    println!(
        "TIMING arm={arm_name} task=sort names={n} round={round} elapsed_ns={elapsed_ns} total_ns={total_ns} repeats={repeats} value={value}"
    );
}

fn run_measure(arm_text: &str, names_path: &str, round: u32, repeats_500: u32, repeats_100k: u32) {
    let arm = parse_arm(arm_text);
    let names = read_names(names_path);
    run_keygen(arm, &names, round);
    run_sort(arm, &names, 500, repeats_500, round);
    run_sort(arm, &names, 100_000, repeats_100k, round);
}

//endregion

//region Order commands

fn write_order(path: &str, order: &[u32]) {
    let mut writer = BufWriter::new(File::create(path).expect("order file creates"));
    for index in order {
        writer.write_all(&index.to_be_bytes()).expect("order writes");
    }
    writer.flush().expect("order flushes");
}

fn run_order(arm_text: &str, names_path: &str, out_path: &str) {
    let arm = parse_arm(arm_text);
    let names = read_names(names_path);
    let start = Instant::now();
    let order = match arm {
        Arm::Icu => {
            let collator = make_icu_collator();
            sort_icu(&collator, &names)
        }
        Arm::Desktop => sort_desktop(&names),
    };
    let elapsed = start.elapsed().as_nanos();
    write_order(out_path, &order);
    let value = checksum_order(&order);
    println!(
        "ORDER arm={arm_text} names={} elapsed_ns={elapsed} value={value} out={out_path}",
        names.len()
    );
}

fn read_order(path: &str, n: usize) -> Vec<u32> {
    let bytes = std::fs::read(path).expect("order file reads");
    assert_eq!(bytes.len(), n * 4, "order file {path} has wrong length");
    let mut order = Vec::with_capacity(n);
    let mut seen = vec![false; n];
    for chunk in bytes.chunks_exact(4) {
        let index = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        assert!((index as usize) < n, "order index out of range");
        assert!(!seen[index as usize], "order repeats an index");
        seen[index as usize] = true;
        order.push(index);
    }
    return order;
}

fn positions_of(order: &[u32]) -> Vec<u32> {
    let mut positions = vec![0u32; order.len()];
    for (position, index) in order.iter().enumerate() {
        positions[*index as usize] = position as u32;
    }
    return positions;
}

fn count_position_differences(left: &[u32], right: &[u32]) -> usize {
    assert_eq!(left.len(), right.len());
    return left
        .iter()
        .zip(right.iter())
        .filter(|(a, b)| a != b)
        .count();
}

fn run_compare(args: &[String]) {
    let names = read_names(&args[0]);
    let hard_cases = read_hard_cases(&args[1]);
    let hard_names: Vec<String> = hard_cases.iter().map(|(_, name)| name.clone()).collect();
    let n = names.len();
    let h = hard_names.len();
    let names_icu = read_order(&args[2], n);
    let names_desktop = read_order(&args[3], n);
    let names_icu4j = read_order(&args[4], n);
    let hard_icu = read_order(&args[5], h);
    let hard_desktop = read_order(&args[6], h);
    let hard_icu4j = read_order(&args[7], h);

    let p_names_icu = positions_of(&names_icu);
    let p_names_desktop = positions_of(&names_desktop);
    let p_names_icu4j = positions_of(&names_icu4j);
    println!("NAMES_COUNT {n}");
    println!(
        "PAIR candidate_vs_desktop {}",
        count_position_differences(&p_names_icu, &p_names_desktop)
    );
    println!(
        "PAIR candidate_vs_icu4j {}",
        count_position_differences(&p_names_icu, &p_names_icu4j)
    );
    println!(
        "PAIR desktop_vs_icu4j {}",
        count_position_differences(&p_names_desktop, &p_names_icu4j)
    );

    let p_hard_icu = positions_of(&hard_icu);
    let p_hard_desktop = positions_of(&hard_desktop);
    let p_hard_icu4j = positions_of(&hard_icu4j);
    println!("HARD_CASES_COUNT {h}");
    println!(
        "HARD_PAIR candidate_vs_desktop {}",
        count_position_differences(&p_hard_icu, &p_hard_desktop)
    );
    println!(
        "HARD_PAIR candidate_vs_icu4j {}",
        count_position_differences(&p_hard_icu, &p_hard_icu4j)
    );
    println!(
        "HARD_PAIR desktop_vs_icu4j {}",
        count_position_differences(&p_hard_desktop, &p_hard_icu4j)
    );
    println!("HARD_CASE_TABLE_BEGIN");
    println!("label\tpos_candidate\tpos_desktop\tpos_icu4j\tdiffering_pairs\tname_escaped");
    for index in 0..h {
        let candidate = p_hard_icu[index] + 1;
        let desktop = p_hard_desktop[index] + 1;
        let icu4j = p_hard_icu4j[index] + 1;
        let mut pairs: Vec<&str> = Vec::new();
        if candidate != desktop {
            pairs.push("candidate_vs_desktop");
        }
        if candidate != icu4j {
            pairs.push("candidate_vs_icu4j");
        }
        if desktop != icu4j {
            pairs.push("desktop_vs_icu4j");
        }
        let pair_text = if pairs.is_empty() {
            "none".to_string()
        } else {
            pairs.join(",")
        };
        println!(
            "{}\t{candidate}\t{desktop}\t{icu4j}\t{pair_text}\t{}",
            hard_cases[index].0,
            escape_name(&hard_names[index])
        );
    }
    println!("HARD_CASE_TABLE_END");
}

//endregion

//region Other commands

fn run_generate_names(out_path: &str, artists: usize, tracks_per_artist: usize) {
    let library = scale_library_tests::build_library(artists, tracks_per_artist);
    let mut writer = BufWriter::new(File::create(out_path).expect("names file creates"));
    for name in &library.names {
        assert!(!name.contains('\n') && !name.contains('\r'), "generated name holds a line break");
        writer.write_all(name.as_bytes()).expect("name writes");
        writer.write_all(b"\n").expect("newline writes");
    }
    writer.flush().expect("names flush");
    println!("GENERATED names={} out={out_path}", library.names.len());
}

fn run_extract_hard_cases(tsv_path: &str, out_path: &str) {
    let cases = read_hard_cases(tsv_path);
    let mut writer = BufWriter::new(File::create(out_path).expect("hard names file creates"));
    for (_, name) in &cases {
        writer.write_all(name.as_bytes()).expect("hard name writes");
        writer.write_all(b"\n").expect("newline writes");
    }
    writer.flush().expect("hard names flush");
    println!("HARD_CASES_EXTRACTED count={} out={out_path}", cases.len());
}

fn assert_send_sync<T: Send + Sync>() {}

fn run_concurrency(names_path: &str) {
    let names = read_names(names_path);
    let sample_len = names.len().min(5000);
    let sample = &names[..sample_len];
    let collator = make_icu_collator();
    assert_send_sync::<CollatorBorrowed<'static>>();
    let expected = make_keys_icu(&collator, sample);
    let threads = 4usize;
    let rounds_per_thread = 20usize;
    let checksums = std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for thread_index in 0..threads {
            let collator_ref = &collator;
            let sample_ref = sample;
            let expected_ref = &expected;
            handles.push(scope.spawn(move || {
                let mut last = 0u64;
                for _ in 0..rounds_per_thread {
                    let keys = make_keys_icu(collator_ref, sample_ref);
                    assert_eq!(keys.as_slice(), expected_ref.as_slice(), "thread {thread_index} key mismatch");
                    last = checksum_keys_icu(&keys);
                    black_box(&keys);
                }
                return last;
            }));
        }
        handles
            .into_iter()
            .map(|handle| handle.join().expect("thread joins"))
            .collect::<Vec<u64>>()
    });
    println!(
        "CONCURRENCY type=CollatorBorrowed<'static> send_sync=yes shared_type=immutable_reference lock_used=no threads={threads} rounds_per_thread={rounds_per_thread} sample_names={sample_len} checksums={checksums:?}"
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() >= 2, "usage: harness <command> ...");
    match args[1].as_str() {
        "generate-names" => {
            let artists: usize = args[3].parse().expect("artists parses");
            let tracks: usize = args[4].parse().expect("tracks parses");
            run_generate_names(&args[2], artists, tracks);
        }
        "extract-hard-cases" => run_extract_hard_cases(&args[2], &args[3]),
        "measure" => {
            let round: u32 = args[4].parse().expect("round parses");
            let repeats_500: u32 = args[5].parse().expect("repeats500 parses");
            let repeats_100k: u32 = args[6].parse().expect("repeats100k parses");
            run_measure(&args[2], &args[3], round, repeats_500, repeats_100k);
        }
        "order" => run_order(&args[2], &args[3], &args[4]),
        "compare" => run_compare(&args[2..]),
        "concurrency" => run_concurrency(&args[2]),
        other => panic!("unknown command {other}"),
    }
}

//endregion

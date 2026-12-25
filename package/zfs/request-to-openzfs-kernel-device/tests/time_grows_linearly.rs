//! What:
//!  The ZFS request crate's pure parts are timed at two sizes of input,
//!  and each test fails when the time grows much faster than the input.
//! Why:
//!  The bytes a caller packs,
//!  the bytes a kernel reply unpacks,
//!  a long name checked
//!  before it enters a fixed field,
//!  and lists embedded in lists are all work on
//!  data whose length the caller or the kernel chooses.
//!  None of these tests opens `/dev/zfs` or starts `zfs`:
//!  every input is made in memory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time_grows_linearly.unit.test.ts
//! ```

// The measured clock exists on Unix only, so this file is empty elsewhere.
#![cfg(unix)]

/// What:
///     `#[path = "..."] mod time_growth;` compiles the named file as a module of this test program,
///     as if its text stood here.
///     It is the one source file of `package/time-growth-with-input-size/core-rust`.
/// Why:
///     This crate goes to crates.io and cannot list that unpublished package as a development dependency;
///     the package's `README.md` says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as timeGrowth from '../../../time-growth-with-input-size/core-rust/src/index.ts';
/// ```
#[path = "../../../time-growth-with-input-size/core-rust/src/lib.rs"]
mod time_growth;

/// Import the checked name type.
/// What:
///     `CheckedName` is a name already checked against the fixed `zfs_cmd_t` field it will enter.
/// Why:
///     One test times checking one long name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CheckedName } from '../src/index.ts';
/// ```
use monochromatic_zfs_request_to_openzfs_kernel_device::CheckedName;
/// Import the names of the fixed text fields.
/// What:
///     `NameField` names `zc_name`,
/// `zc_value` or `zc_string`,
///     each with its own byte bound.
/// Why:
///     The long-name test checks against `zc_value`,
/// the largest bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NameField } from '../src/index.ts';
/// ```
use monochromatic_zfs_request_to_openzfs_kernel_device::NameField;
/// Import the packed name-value list type.
/// What:
///     `NvList` holds the pairs of a native name-value list and packs and unpacks them.
/// Why:
///     Three tests build,
/// pack and read lists of different shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NvList } from '../src/index.ts';
/// ```
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
/// Import the hiding of a value from the optimiser.
/// What:
///     `black_box(x)` returns `x` while telling the compiler to assume it is used.
/// Why:
///     The timed work must not be skipped because nobody reads its result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;

/// What:
///     How many pairs the smaller timed list has before the measurement doubles it.
/// Why:
///     A list of many names built through the builders took time with the square of
///     the count;
///     a few thousand pairs already shows that growth while staying quick
///     for one pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_PAIR_COUNT = 2000;
/// ```
const FIRST_PAIR_COUNT: usize = 2_000;

/// What:
///     How many pairs the packed list read by `unpack` starts with.
/// Why:
///     Decoding one pair per item is one pass;
///     a few thousand pairs gives the growing input the measurement needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_READ_PAIR_COUNT = 2000;
/// ```
const FIRST_READ_PAIR_COUNT: usize = 2_000;

/// What:
///     How many times one timed run checks the same long name.
/// Why:
///     A valid name is at most `NameField::CommandValue.max_bytes() - 1` bytes,
///     and checking one of those once is far shorter than the measurement's shortest
///     trusted time;
///     checking it many times in one run keeps every timed name valid
///     while only the name's byte length changes between sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKS_PER_RUN = 5000;
/// ```
const CHECKS_PER_RUN: usize = 5_000;

/// What:
///     How many embedded inner lists the smaller nested-list input holds.
/// Why:
///     Writing and reading a list of lists is linear in the total bytes;
///     a thousand groups is enough to reach the measurement's shortest trusted time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_NESTED_GROUP_COUNT = 1000;
/// ```
const FIRST_NESTED_GROUP_COUNT: usize = 1_000;

/// What:
///     Build one packed list holding `pair_count` `u64` pairs with distinct names.
/// Why:
///     The input bytes of the reading test stand for a kernel reply,
///     and building them outside the timed call leaves only decoding timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packedListOf(pairCount: number): Uint8Array
/// ```
fn packed_list_of(pair_count: usize) -> Vec<u8> {
    // What:     `NvList::new()` is an empty list carrying `NV_UNIQUE_NAME`.
    // Why:      Every pair appended below is a distinct name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const list = new NvList();
    // ```
    let mut list: NvList = NvList::new();
    for index in 0..pair_count {
        // What:     `format!("...")` builds an owned name;
        //           `u64::try_from(index)` turns the list position into the wire's unsigned 64-bit value
        //           and `.expect("...")` stops the test when the number does not fit.
        // Why:      Each pair has a name of its own and a binary value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // list.addU64(`property-${index}`, BigInt(index));
        // ```
        let value: u64 = u64::try_from(index).expect("a list position fits in u64");
        list.add_u64(format!("property-{index}"), value);
    }
    // The packed bytes, ready for the reading test to unpack.
    return list.pack().expect("the list packs");
}

/// What:
///     `#[test]` marks a test.
///     Builds a list of `pair_count` string pairs through the builders and packs it.
/// Why:
///     A caller writing a list of many properties chooses the count;
///     replacing an earlier name must not walk the whole list for every new name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('writes a list of many pairs in time that grows with their count', () => { ... });
/// ```
#[test]
fn writing_a_list_of_many_pairs_is_linear() {
    time_growth::assert_time_grows_linearly(
        "a list of many string pairs built through the builders and packed",
        FIRST_PAIR_COUNT,
        |pair_count: usize| return pair_count,
        |pair_count: &mut usize| {
            // What:     `NvList::new()` is an empty list carrying `NV_UNIQUE_NAME`.
            // Why:      The timed work starts from an empty list on every run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const list = new NvList();
            // ```
            let mut list: NvList = NvList::new();
            for index in 0..*pair_count {
                // What:     `add_str` appends one string pair; `format!` makes a distinct owned name.
                // Why:      Every pair is a new name, so the old list builder walked all earlier pairs.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // list.addStr(`property-${index}`, 'value');
                // ```
                list.add_str(format!("property-{index}"), "value");
            }
            // What:     `.expect("...")` takes the value out of a `Result` and stops the test on an error.
            // Why:      Packing every built list is part of writing it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const packed = list.pack();
            // ```
            let packed: Vec<u8> = list.pack().expect("the list packs");
            black_box(packed);
        },
    );
}

/// What:
///     `#[test]` marks a test.
///     Reads a packed list of `pair_count` `u64` pairs.
/// Why:
///     A kernel reply's pair count is the kernel's choice;
///     decoding each pair must be one pass over the reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reads a list of many pairs in time that grows with their count', () => { ... });
/// ```
#[test]
fn reading_a_list_of_many_pairs_is_linear() {
    time_growth::assert_time_grows_linearly(
        "a packed list of many u64 pairs decoded",
        FIRST_READ_PAIR_COUNT,
        packed_list_of,
        |packed: &mut Vec<u8>| {
            // What:     `NvList::unpack` reads the packed bytes into pairs,
            //           `.expect("...")` stops the test on a refusal.
            // Why:      This is the timed read of a kernel-shaped reply.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const decoded = NvList.unpack(packed);
            // ```
            let decoded: NvList = NvList::unpack(packed).expect("the packed list reads");
            black_box(decoded);
        },
    );
}

/// What:
///     `#[test]` marks a test.
///     Checks one valid long name `CHECKS_PER_RUN` times at each size.
/// Why:
///     A caller chooses a dataset name's length,
///     and the check against the field bound must scan and copy it in one pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('checks a long name in time that grows with its length', () => { ... });
/// ```
#[test]
fn checking_a_long_name_is_linear() {
    // What:     The largest valid length of `zc_value`, one less than its bytes with the NUL.
    // Why:      Both sizes below stay valid, so every timed check also copies the name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const largest = NameField.CommandValue.max_bytes() - 1;
    // ```
    let largest: usize = NameField::CommandValue
        .max_bytes()
        - 1;
    // What:     The smaller size is a quarter of the largest, so the measurement's larger size is that largest.
    // Why:      `NameField::CommandValue` holds at most `max_bytes()` bytes; larger names are refused for length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = Math.floor(largest / 4);
    // ```
    let first: usize = largest / 4;
    time_growth::assert_time_grows_linearly(
        "one long valid name checked against its field bound",
        first,
        |name_bytes: usize| return "a".repeat(name_bytes),
        |name: &mut String| {
            for _check in 0..CHECKS_PER_RUN {
                // What:     `.as_str()` lends the owned text as a borrowed `&str`;
                //           `CheckedName::new` checks and copies it, and `.is_err()` answers whether it was refused.
                // Why:      The check is the part whose time must grow with the name's length.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // blackBox(CheckedName.new(NameField.CommandValue, name).isErr());
                // ```
                let checked = CheckedName::new(NameField::CommandValue, name.as_str());
                black_box(checked.is_err());
            }
        },
    );
}

/// What:
///     `#[test]` marks a test.
///     Builds,
///     packs and reads a list whose pairs are embedded lists of their own.
/// Why:
///     A caller's property list and a kernel reply's property list can hold lists inside lists;
///     writing and reading the whole tree must stay one pass over its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('writes and reads lists inside lists in time that grows with their count', () => { ... });
/// ```
#[test]
fn lists_inside_lists_are_written_and_read_in_linear_time() {
    time_growth::assert_time_grows_linearly(
        "a list of many embedded lists built, packed and decoded",
        FIRST_NESTED_GROUP_COUNT,
        |group_count: usize| return group_count,
        |group_count: &mut usize| {
            // What:     `NvList::new()` is an empty outer list.
            // Why:      Each group below is one embedded list pair added to it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const outer = new NvList();
            // ```
            let mut outer: NvList = NvList::new();
            for index in 0..*group_count {
                // What:     `NvList::new()` is an empty inner list for this group.
                // Why:      The embedded list carries two pairs of its own.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const inner = new NvList();
                // ```
                let mut inner: NvList = NvList::new();
                // What:     `u64::try_from(index)` converts the position; `.expect("...")` refuses one that does not fit.
                // Why:      The inner pair carries a binary value.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // inner.addU64('value', BigInt(index));
                // ```
                let value: u64 = u64::try_from(index).expect("a group position fits in u64");
                inner.add_u64("value", value);
                // What:     `add_bool_flag` adds a valueless flag pair.
                // Why:      The inner list has a second pair, so its child stream is not empty.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // inner.addBoolFlag('present');
                // ```
                inner.add_bool_flag("present");
                // What:     `add_nvlist` embeds `inner` under a distinct outer name.
                // Why:      This is the lists-inside-lists shape being timed.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // outer.addNvlist(`group-${index}`, inner);
                // ```
                outer.add_nvlist(format!("group-{index}"), inner);
            }
            // What:     `pack` writes the whole tree, `.expect("...")` stops the test on a refusal.
            // Why:      Writing the nested tree is one of the timed parts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const packed = outer.pack();
            // ```
            let packed: Vec<u8> = outer.pack().expect("the nested list packs");
            // What:     `unpack` reads the nested tree back, `.expect("...")` stops the test on a refusal.
            // Why:      Reading the nested tree is the other timed part.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const decoded = NvList.unpack(packed);
            // ```
            let decoded: NvList = NvList::unpack(&packed).expect("the nested list reads");
            black_box(decoded);
        },
    );
}

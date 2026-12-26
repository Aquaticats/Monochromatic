//! What:
//!     Holds the peak resident memory of a fresh process holding 104969 vectors of 1024 numbers to the block's size plus a derived bound.
//! Why:
//!     The plan measured 108 to 109 MB at the peak with four threads,
//!     and an accidental copy per thread or an unplanned allocation would break that promise without failing any correctness test.

/// What:
///     `crate::{Neighbour, Vectors}` are the answer record and the collection under test.
/// Why:
///     The child process builds the full-size collection,
///     searches two chosen queries and reads the answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Neighbour, Vectors } from "./index.ts";
/// ```
use crate::{
    Neighbour,
    Vectors,
};

/// What:
///     `const FULL_SIZE_VECTOR_COUNT: usize = 104_969` is the plan's live passage count at full size.
/// Why:
///     The measured peak of 108 to 109 MB was for this many vectors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FULL_SIZE_VECTOR_COUNT = 104969;
/// ```
const FULL_SIZE_VECTOR_COUNT: usize = 104_969;
/// What:
///     `const FULL_SIZE_WIDTH: usize = 1024` is the number of numbers in a `voyage-4-large` sized vector of the plan's fixture.
/// Why:
///     One byte per number times this width and the count is the block whose size the bound starts from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FULL_SIZE_WIDTH = 1024;
/// ```
const FULL_SIZE_WIDTH: usize = 1024;
/// What:
///     `const FEW_QUERY_INDICES: [usize; 2] = [0, 1]` searches two chosen vectors at full size.
/// Why:
///     The search workspace and collection memory do not depend on how many query vectors are searched,
///     so two keep the test quick while exercising a chosen search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FEW_QUERY_INDICES = [0, 1];
/// ```
const FEW_QUERY_INDICES: [usize; 2] = [0, 1];
/// What:
///     `const FEW_NEIGHBOURS: usize = 5` asks for the plan's five nearest neighbours.
/// Why:
///     Answer storage is derived from this count and the query count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FEW_NEIGHBOURS = 5;
/// ```
const FEW_NEIGHBOURS: usize = 5;
/// What:
///     `const SEARCH_THREADS: usize = 4` is the plan's default thread count and the measured peak's thread count.
/// Why:
///     Memory must stay bounded with the four threads the first user chooses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEARCH_THREADS = 4;
/// ```
const SEARCH_THREADS: usize = 4;
/// What:
///     `const FIXED_WORK_BOUND_BYTES: u64 = 2 * 1024 * 1024` is the bound for everything besides the byte block,
///     the inverse lengths and the answers.
///     `u64` is the unsigned 64-bit integer (siblings:
///     `usize`,
///     `u32`),
///     used so KiB and byte sums never round or wrap.
/// Why:
///     The remaining resident memory is the one 1024-byte row buffer,
///     four worker stacks' touched pages,
///     four heaps of at most five candidates,
///     allocator rounding of the answer lists,
///     and a margin for compiler and runtime stacks;
///     two mebibytes covers those,
///     and the test prints the measured growth so a reader can compare it with this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXED_WORK_BOUND_BYTES = 2 * 1024 * 1024;
/// ```
const FIXED_WORK_BOUND_BYTES: u64 = 2 * 1024 * 1024;
/// What:
///     `const FIXED_PROCESS_BOUND_BYTES: u64 = 8 * 1024 * 1024` bounds the whole process's peak over the byte block,
///     inverse lengths and answers.
/// Why:
///     The fresh child's own baseline before the collection was 3328 KiB on 2026-12-26;
///     adding the two-mebibyte work bound gives about 5.2 MiB,
///     and eight mebibytes leaves room for a different test binary build without masking a copied block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXED_PROCESS_BOUND_BYTES = 8 * 1024 * 1024;
/// ```
const FIXED_PROCESS_BOUND_BYTES: u64 = 8 * 1024 * 1024;
/// What:
///     `const MEMORY_CHILD_VARIABLE: &str = "MONOCHROMATIC_NEAREST_VECTORS_MEMORY_CHILD"` names the environment variable that makes the test process measure instead of spawn a child.
///     `&str` is borrowed text (sibling:
///     `String`,
///     owned).
/// Why:
///     The peak is a property of one whole process,
///     and a fresh child has no other test's allocations in its high-water mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEMORY_CHILD_VARIABLE = "MONOCHROMATIC_NEAREST_VECTORS_MEMORY_CHILD";
/// ```
const MEMORY_CHILD_VARIABLE: &str = "MONOCHROMATIC_NEAREST_VECTORS_MEMORY_CHILD";
/// What:
///     `const MEMORY_TEST_NAME: &str = "memory_bound_tests::the_full_size_collection_stays_within_its_memory_bound"` is the exact test name the child runs.
/// Why:
///     The test binary is started with `--exact` naming this one test so the child runs only the measurement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEMORY_TEST_NAME = "memory_bound_tests::the_full_size_collection_stays_within_its_memory_bound";
/// ```
const MEMORY_TEST_NAME: &str =
    "memory_bound_tests::the_full_size_collection_stays_within_its_memory_bound";

/// What:
///     `fn peak_resident_kib() -> Option<u64>` reads this process's peak resident set size in KiB from the kernel's `/proc/self/status` `VmHWM` line.
///     `Option<u64>` is either `Some(...)` with the number or `None` when the line is absent.
/// Why:
///     The kernel records the process's high-water mark without an allocator hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function peakResidentKib(): number | undefined { /* read /proc/self/status VmHWM */ }
/// ```
fn peak_resident_kib() -> Option<u64> {
    // What:     `let status: String = std::fs::read_to_string("/proc/self/status").expect(...)` reads this process's Linux status file as owned text.
    //     `.expect(...)` unwraps the read result and panics with the message when the file cannot be read.
    // Why:      Linux exposes `VmHWM` in that file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = readFileSync("/proc/self/status", "utf8");
    // ```
    let status: String = std::fs::read_to_string("/proc/self/status")
        .expect("the kernel provides /proc/self/status");
    // What:     `for line in status.lines()` walks each line of the file.
    // Why:      The `VmHWM` line must be found among the others.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of status.split("\n")) { /* find VmHWM */ }
    // ```
    for line in status.lines() {
        // What:     `let Some(rest) = line.strip_prefix("VmHWM:") else { continue; };` tries to remove the `VmHWM:` prefix, continuing on lines that do not start with it.
        //     `strip_prefix` returns `Option<&str>`; `Some(rest)` binds the borrowed remainder, `else` handles `None`.
        // Why:      Only the high-water-mark line holds the number this test needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!line.startsWith("VmHWM:")) continue; const rest = line.slice(6);
        // ```
        let Some(rest): Option<&str> = line.strip_prefix("VmHWM:") else {
            // What:     Skips a line that is not the high-water mark.
            // Why:      The loop continues to the next status line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        };
        // What:     `let number: &str = rest.split_whitespace().next()?;` takes the first whitespace-separated word after the prefix.
        //     The `?` operator on `Option` returns `None` from this function when there is no word.
        // Why:      The word is the KiB number before the `kB` unit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const number = rest.trim().split(/\s+/)[0];
        // ```
        let number: &str = rest.split_whitespace().next()?;
        // What:     `return number.parse::<u64>().ok();` parses the word as a `u64` and converts the result to `Option<u64>`.
        //     `.ok()` turns `Ok(value)` into `Some(value)` and `Err(_)` into `None`.
        // Why:      The caller needs the number or nothing, not a conversion error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return /^\d+$/.test(number) ? Number(number) : undefined;
        // ```
        return number.parse::<u64>().ok();
    }
    // What:     Returns `None` when no `VmHWM` line was found.
    // Why:      The `Option` return type allows a missing line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///     `fn build_full_size_collection() -> Vectors` builds and fills the full-size collection with one reusable 1024-byte row.
/// Why:
///     The child's workload must allocate the exact reserved block and keep no other large temporary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildFullSizeCollection(): Vectors { /* withCapacity and addBytes loop */ }
/// ```
fn build_full_size_collection() -> Vectors {
    // What:     `let mut row: Vec<i8> = vec![0; FULL_SIZE_WIDTH];` makes one reusable row of 1024 signed bytes.
    // Why:      Every `add_bytes` copies from this one small buffer, so no per-vector temporary is allocated during the measurement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = new Int8Array(FULL_SIZE_WIDTH);
    // ```
    let mut row: Vec<i8> = vec![0; FULL_SIZE_WIDTH];
    // What:     `for (slot, byte) in row.iter_mut().enumerate()` fills the row's bytes once with their slot numbers.
    //     `iter_mut()` lends each byte mutably; `*byte = ...` writes through that borrow.
    // Why:      The row must be nonzero so `add_bytes` accepts it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // row.forEach((_, slot) => { row[slot] = (slot % 127) + 1; });
    // ```
    for (slot, byte) in row.iter_mut().enumerate() {
        // What:     Sets this byte to 1 through 127, never zero.
        // Why:      A nonzero pattern gives every vector a valid direction and length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // row[slot] = (slot % 127) + 1;
        // ```
        *byte = (slot % 127 + 1) as i8;
    }
    // What:     `let mut vectors: Vectors = Vectors::with_capacity(FULL_SIZE_WIDTH, FULL_SIZE_VECTOR_COUNT).expect(...)` reserves the final block and norm storage before adding.
    // Why:      Exact reservation avoids a growing `Vec` holding an old and a larger new block at the peak.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectors = Vectors.withCapacity(FULL_SIZE_WIDTH, FULL_SIZE_VECTOR_COUNT);
    // ```
    let mut vectors: Vectors = Vectors::with_capacity(FULL_SIZE_WIDTH, FULL_SIZE_VECTOR_COUNT)
        .expect("the full-size width and count are representable");
    // What:     `for vector_index in 0..FULL_SIZE_VECTOR_COUNT` adds one vector per iteration.
    // Why:      The collection must hold the full-size count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let vectorIndex = 0; vectorIndex < FULL_SIZE_VECTOR_COUNT; vectorIndex += 1) { /* add one vector */ }
    // ```
    for vector_index in 0..FULL_SIZE_VECTOR_COUNT {
        // What:     Changes the row's first byte so rows differ a little while keeping the rest of the shared pattern.
        // Why:      The collection holds varied vectors rather than one repeated row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // row[0] = (vectorIndex % 127) + 1;
        // ```
        row[0] = (vector_index % 127 + 1) as i8;
        // What:     `vectors.add_bytes(&row).expect(...)` copies the row into the block and computes its inverse length.
        // Why:      The full-size collection is filled through the byte path without temporary `f32` rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // vectors.addBytes(row);
        // ```
        vectors
            .add_bytes(&row)
            .expect("every generated row is nonzero and has the collection's width");
    }
    // What:     Returns the filled collection.
    // Why:      The child measures the search over it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return vectors;
    // ```
    return vectors;
}

/// What:
///     `fn measure_in_child_process()` runs the full-size build and search in this process and asserts the growth stays within the derived bound.
/// Why:
///     The fresh process's `VmHWM` before and after the workload gives the added peak without another test's allocations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measureInChildProcess(): void { /* assert growth <= bound */ }
/// ```
fn measure_in_child_process() {
    // What:     Reads the process's peak resident size before building the collection.
    // Why:      Subtracting this baseline leaves the collection, norms, answers and worker storage as the measured growth.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beforeKib = peakResidentKib();
    // ```
    let before_kib: u64 = peak_resident_kib().expect("the kernel reports VmHWM");
    // What:     Builds the full-size collection.
    // Why:      Its block and inverse lengths are the main part of the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectors = buildFullSizeCollection();
    // ```
    let vectors: Vectors = build_full_size_collection();
    // What:     Asserts the collection holds every full-size vector.
    // Why:      A short collection would make the memory bound easier to pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.len()).toBe(FULL_SIZE_VECTOR_COUNT);
    // ```
    assert_eq!(vectors.len(), FULL_SIZE_VECTOR_COUNT);
    // What:     Searches the two chosen queries for five neighbours each with four threads.
    // Why:      The worker threads and answer lists are part of the memory the test bounds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answers = vectors.nearestChosen(FEW_QUERY_INDICES, FEW_NEIGHBOURS, () => true, SEARCH_THREADS);
    // ```
    let answers: Vec<Vec<Neighbour>> = vectors
        .nearest_chosen(
            &FEW_QUERY_INDICES,
            FEW_NEIGHBOURS,
            |_query, _candidate| return true,
            SEARCH_THREADS,
        )
        .expect("the full-size chosen search succeeds");
    // What:     Asserts each query received its five answers.
    // Why:      The search did the full work the bound accounts for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(answers.length).toBe(2); expect(answers.every((answer) => answer.length === 5)).toBe(true);
    // ```
    assert_eq!(answers.len(), FEW_QUERY_INDICES.len());
    assert!(
        answers
            .iter()
            .all(|answer| return answer.len() == FEW_NEIGHBOURS)
    );
    // What:     Reads the process's peak resident size after the search.
    // Why:      The high-water mark covers every allocation and touched page of the workload.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const afterKib = peakResidentKib();
    // ```
    let after_kib: u64 = peak_resident_kib().expect("the kernel reports VmHWM");
    // What:     `let vectors_bytes: u64 = (FULL_SIZE_VECTOR_COUNT as u64) * (FULL_SIZE_WIDTH as u64);` is the one block's byte size.
    // Why:      The brief's bound starts at the size of the vectors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectorsBytes = BIGINT(FULL_SIZE_VECTOR_COUNT * FULL_SIZE_WIDTH);
    // ```
    let vectors_bytes: u64 = (FULL_SIZE_VECTOR_COUNT as u64) * (FULL_SIZE_WIDTH as u64);
    // What:     `let norms_bytes: u64 = (FULL_SIZE_VECTOR_COUNT as u64) * (std::mem::size_of::<f32>() as u64);` is the inverse-length list's byte size.
    //     `std::mem::size_of::<f32>()` asks the compiler for one `f32`'s size in bytes.
    // Why:      The stored inverse length per vector is needed for cosine similarity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const normsBytes = FULL_SIZE_VECTOR_COUNT * 4;
    // ```
    let norms_bytes: u64 = (FULL_SIZE_VECTOR_COUNT as u64) * (std::mem::size_of::<f32>() as u64);
    // What:     `let one_answer_bytes: u64 = std::mem::size_of::<Vec<Neighbour>>() as u64 + (FEW_NEIGHBOURS as u64) * (std::mem::size_of::<Neighbour>() as u64);` is one query's answer list header plus its five records.
    // Why:      The returned answers are what the answers need to hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oneAnswerBytes = 24 + FEW_NEIGHBOURS * 16;
    // ```
    let answer_bytes: u64 = (FEW_QUERY_INDICES.len() as u64)
        * ((std::mem::size_of::<Vec<Neighbour>>() as u64)
            + (FEW_NEIGHBOURS as u64) * (std::mem::size_of::<Neighbour>() as u64));
    // What:     Adds the three parts and the fixed worker allowance into `bound_bytes`.
    // Why:      This is the derived bound the assertion states.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const boundBytes = vectorsBytes + normsBytes + answerBytes + FIXED_WORK_BOUND_BYTES;
    // ```
    let bound_bytes: u64 = vectors_bytes + norms_bytes + answer_bytes + FIXED_WORK_BOUND_BYTES;
    // What:     `let growth_kib: u64 = after_kib.saturating_sub(before_kib);` is the added peak resident memory in KiB.
    // Why:      The high-water mark only rises, and `saturating_sub` avoids a wrapped difference if the kernel reports the same value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const growthKib = Math.max(0, afterKib - beforeKib);
    // ```
    let growth_kib: u64 = after_kib.saturating_sub(before_kib);
    // What:     `let growth_bytes: u64 = growth_kib * 1024;` converts KiB to bytes because the kernel reports KiB.
    // Why:      The bound's terms are byte counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const growthBytes = growthKib * 1024;
    // ```
    let growth_bytes: u64 = growth_kib * 1024;
    // What:     `let absolute_bound_bytes: u64 = vectors_bytes + norms_bytes + answer_bytes + FIXED_PROCESS_BOUND_BYTES;` is the bound on the whole process's peak.
    // Why:      The brief asks that the process's peak stay within the size of the vectors plus a derived bound, which includes the test binary's own baseline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absoluteBoundBytes = vectorsBytes + normsBytes + answerBytes + FIXED_PROCESS_BOUND_BYTES;
    // ```
    let absolute_bound_bytes: u64 =
        vectors_bytes + norms_bytes + answer_bytes + FIXED_PROCESS_BOUND_BYTES;
    // What:     `let absolute_bytes: u64 = after_kib * 1024;` is the whole process's peak in bytes.
    // Why:      Comparing it with the absolute bound states the brief's peak claim directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absoluteBytes = afterKib * 1024;
    // ```
    let absolute_bytes: u64 = after_kib * 1024;
    // What:     Prints the baseline, peak, growth and every term of both bounds.
    // Why:      A reader of the test log sees the measurement and the derivation side by side.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`full-size-peak-before-kib=${beforeKib} ...`);
    // ```
    println!(
        "full-size-peak-before-kib={before_kib} full-size-peak-after-kib={after_kib} full-size-growth-kib={growth_kib} vectors-bytes={vectors_bytes} norms-bytes={norms_bytes} answers-bytes={answer_bytes} fixed-work-bound-bytes={FIXED_WORK_BOUND_BYTES} bound-bytes={bound_bytes} absolute-bytes={absolute_bytes} absolute-bound-bytes={absolute_bound_bytes}"
    );
    // What:     Asserts the growth stays within the derived growth bound.
    // Why:      A copy per thread or a growing block would exceed it, while the exact block and small worker storage stay under it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(growthBytes).toBeLessThanOrEqual(boundBytes);
    // ```
    assert!(
        growth_bytes <= bound_bytes,
        "the full-size search grew the process by {growth_bytes} bytes, over the bound {bound_bytes} bytes (vectors {vectors_bytes}, norms {norms_bytes}, answers {answer_bytes}, fixed work {FIXED_WORK_BOUND_BYTES})"
    );
    // What:     Asserts the whole process's peak stays within the byte block, inverse lengths, answers and the process allowance.
    // Why:      The brief asks the peak of the process to stay within the size of the vectors plus a derived bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(absoluteBytes).toBeLessThanOrEqual(absoluteBoundBytes);
    // ```
    assert!(
        absolute_bytes <= absolute_bound_bytes,
        "the full-size process peaked at {absolute_bytes} bytes, over the absolute bound {absolute_bound_bytes} bytes (vectors {vectors_bytes}, norms {norms_bytes}, answers {answer_bytes}, process and work {FIXED_PROCESS_BOUND_BYTES})"
    );
}

/// What:
///     `#[test] fn the_full_size_collection_stays_within_its_memory_bound()` starts a fresh copy of this test binary with the measuring variable set,
///     or measures in this process when it is that copy.
/// Why:
///     A process's peak resident memory includes every allocation in it,
///     so the measurement runs in a child with no other test's memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("keeps full-size peak memory within its bound", () => { /* spawn child or measure */ });
/// ```
#[test]
fn the_full_size_collection_stays_within_its_memory_bound() {
    // What:     `if std::env::var_os(MEMORY_CHILD_VARIABLE).is_some()` checks whether this process is the measuring child.
    //     `var_os` reads an environment variable as an owned OS string, and `.is_some()` tests presence.
    // Why:      The child runs the measurement; the parent starts the child and reports its result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env[MEMORY_CHILD_VARIABLE] !== undefined) { measureInChildProcess(); return; }
    // ```
    if std::env::var_os(MEMORY_CHILD_VARIABLE).is_some() {
        // What:     Runs the measurement in this fresh child process.
        // Why:      Its `VmHWM` started at the test binary's own baseline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // measureInChildProcess();
        // ```
        measure_in_child_process();
        // What:     Returns from the test body after the child measured and asserted.
        // Why:      The child must not start another child.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What:     `let binary: std::path::PathBuf = std::env::current_exe().expect(...)` gets this running test binary's path.
    //     `PathBuf` is an owned file path (sibling: borrowed `Path`).
    // Why:      The parent starts the same test binary as the measuring child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const binary = process.execPath;
    // ```
    let binary: std::path::PathBuf = std::env::current_exe().expect("the test binary has a path");
    // What:     Starts the child with `--exact MEMORY_TEST_NAME --nocapture` and the child variable set.
    //     `Command` builds a program call without a shell; `.args([...])` adds the arguments; `.env(...)` sets one variable; `.output()` runs it and collects its output.
    // Why:      The child runs only this test and inherits `--nocapture` so its printed numbers reach the parent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync(binary, ["--exact", MEMORY_TEST_NAME, "--nocapture"], { env: { ...process.env, [MEMORY_CHILD_VARIABLE]: "1" } });
    // ```
    let output: std::process::Output = std::process::Command::new(binary)
        .args(["--exact", MEMORY_TEST_NAME, "--nocapture"])
        .env(MEMORY_CHILD_VARIABLE, "1")
        .output()
        .expect("the child test process runs");
    // What:     `let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();` decodes the child's standard output and owns the text.
    //     `from_utf8_lossy` replaces invalid bytes with a replacement character; `.into_owned()` copies the decoded view.
    // Why:      The failure message and printed measurement are shown to the reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout = output.stdout.toString("utf8");
    // ```
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    // What:     `println!("{stdout}");` prints the child's lines into this test's output.
    // Why:      The measurement numbers remain visible in a passing run's log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(stdout);
    // ```
    println!("{stdout}");
    // What:     `assert!(output.status.success(), ...)` stops the parent if the child failed, showing both output streams.
    //     `output.status` is the child's exit status; `String::from_utf8_lossy(&output.stderr)` decodes its error text.
    // Why:      The child's assertion is the actual memory check, and its failure must fail the test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.status).toBe(0);
    // ```
    assert!(
        output.status.success(),
        "the memory-measuring child failed:\n{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

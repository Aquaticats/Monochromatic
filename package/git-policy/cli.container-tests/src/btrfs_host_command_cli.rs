//! What:
//!  The command-line grammar and main catch of the btrfs host test wrapper.
//! Why:
//!  The TypeScript takes the first word after the script as the program and
//!  every remaining word as its arguments,
//!  throws the usage sentence when that program word is missing or empty,
//!  and prints a caught error sentence on standard error with status one.
//!  `clap` parses the words while keeping flags,
//!  separators,
//!  empty words and
//!  non-ASCII words byte for byte.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const words = process.argv.slice(2);
//! const [program, ...args] = words;
//! if (program === undefined || program.length === 0) throw new Error(usage);
//! process.exitCode = await main();
//! ```

/// Import the typed wrapper refusals and usage sentence.
///
/// What:
///  `BtrfsHostCommandError` carries the failure channels and `USAGE_MESSAGE`
///  is the exact sentence the usage refusal prints;
///  the sibling local literal could drift from the error module.
/// Why:
///  parsing and printing share one refusal type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('usage: native-test-host-btrfs.ts <program> [words...]');
/// ```
use crate::btrfs_host_command_error::{
    BtrfsHostCommandError,
    USAGE_MESSAGE,
};
/// Import the asynchronous child runner.
///
/// What:
///  `run_and_summarize_awaiting` starts the chosen child and tees its output;
///  the sibling sync runner would require another runtime here.
/// Why:
///  the clap entry runs inside the runtime built by the binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runAndSummarize } from './native-test-host-btrfs.ts';
/// ```
use crate::btrfs_host_command_supervised_tee::{
    BlockingStreamWriter,
    run_and_summarize_awaiting,
};
/// Import clap's parser derive.
///
/// What:
///  `Parser` turns the declared word field into a command-line parser;
///  the sibling hand-written scan would not use the repository's chosen parser.
/// Why:
///  command arguments use `clap` by repository decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // node:util parseArgs not used; every word is positional.
/// ```
use clap::Parser;
/// Import tokio's async write trait for the output streams.
///
/// What:
///  `AsyncWrite` lets the CLI catch write its error sentence to either stream;
///  the sibling `std::io::Write` cannot write an async target.
/// Why:
///  the runner writes through async writers on the runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(text);
/// ```
use tokio::io::{
    AsyncWrite,
    AsyncWriteExt,
};

/// The clap program name used only for error formatting.
///
/// What:
///  `PARSER_PROGRAM_NAME` is the binary name clap sees as argv zero;
///  the sibling TypeScript script name is the value of `USAGE_MESSAGE`.
/// Why:
///  captured user-facing messages keep the TypeScript name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parserName = 'run_btrfs_host_tests';
/// ```
const PARSER_PROGRAM_NAME: &str = "run_btrfs_host_tests";

/// The first word prepended so clap keeps a leading `--` as a word.
///
/// What:
///  `ARGUMENT_SENTINEL` is always parsed first and then removed;
///  the sibling parsing the raw words directly would let clap consume a leading
///  `--` as its options terminator.
/// Why:
///  the TypeScript treats `--` as a program or argument word,
///  so the Rust CLI
///  must keep every word unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = 'btrfs-host-command-first-word';
/// ```
const ARGUMENT_SENTINEL: &str = "btrfs-host-command-first-word";

/// The clap grammar that captures every word after the program name.
///
/// What:
///  `BtrfsHostCommandWords` holds one trailing positional list with hyphen
///  values allowed;
///  the sibling declared flags would consume the words meant for the child.
/// Why:
///  the wrapper forwards arbitrary program arguments such as `--offline` and `--`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = process.argv.slice(2);
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "native-test-host-btrfs.ts",
    disable_help_flag = true,
    disable_version_flag = true
)]
struct BtrfsHostCommandWords {
    /// Every word after the program name,
    /// preserved in order.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true, value_name = "WORDS")]
    words: Vec<String>,
}

/// What the wrapper command line asks to do.
///
/// What:
///  `BtrfsHostCommandInvocation` is either the usage refusal or one chosen
///  program with its argument words;
///  the sibling returning an optional pair would hide the usage case.
/// Why:
///  parsing and running branch once on this typed choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Invocation = { kind: 'usage' } | { kind: 'run'; program: string; args: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BtrfsHostCommandInvocation {
    /// No program word or an empty program word was given.
    Usage,
    /// The chosen child program and its argument words.
    Run {
        /// The program word to start.
        program: String,
        /// Every word handed to that program after its name.
        argument_words: Vec<String>,
    },
}

/// Parse the words after the binary name into the wrapper invocation.
///
/// What:
///  `raw_words` is borrowed because the caller prints the same words in errors;
///  the sibling taking `Vec<String>` would consume them.
///  A sentinel first word keeps a leading `--` and any hyphen word as positional
///  values for clap,
///  and is removed before the program word is read.
/// Why:
///  the TypeScript slices `process.argv` from index two and takes the first
///  remaining word as the program without interpreting flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [program, ...args] = process.argv.slice(2);
/// if (program === undefined || program.length === 0) return { kind: 'usage' };
/// return { kind: 'run', program, args };
/// ```
pub fn parse_btrfs_host_command_words(
    raw_words: &[String],
) -> Result<BtrfsHostCommandInvocation, BtrfsHostCommandError> {
    // What: build the argv array clap parses with program name and sentinel first.
    // Why:  the sentinel makes clap treat every following word as a positional value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = ['run_btrfs_host_tests', SENTINEL, ...rawWords];
    // ```
    let mut argv: Vec<String> = Vec::with_capacity(raw_words.len().saturating_add(2));
    argv.push(String::from(PARSER_PROGRAM_NAME));
    argv.push(String::from(ARGUMENT_SENTINEL));
    argv.extend(raw_words.iter().cloned());
    // What: parse the words with clap and map a parse error to the I/O sentence channel.
    // Why:  every word is accepted in practice, and a parser failure still prints one sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = parseWords(argv);
    // ```
    let parsed: BtrfsHostCommandWords = match BtrfsHostCommandWords::try_parse_from(argv) {
        Ok(parsed) => parsed,
        Err(error) => {
            return Err(BtrfsHostCommandError::Io {
                message: error.to_string(),
            });
        }
    };
    // What: take the sentinel word back out of the parsed list.
    // Why:  it was only a marker for clap and is not a word of the wrapper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = parsed.words.slice(1);
    // ```
    let mut words: Vec<String> = parsed.words;
    let sentinel: Option<String> = words.first().cloned();
    if sentinel.as_deref() != Some(ARGUMENT_SENTINEL) {
        return Err(BtrfsHostCommandError::Io {
            message: String::from("the argument parser did not return its leading word"),
        });
    }
    let _removed_sentinel: String = words.remove(0);
    // What: refuse with usage when no program word remains.
    // Why:  the TypeScript throws the usage sentence for an absent program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (words.length === 0) return { kind: 'usage' };
    // ```
    let Some(program_word) = words.first() else {
        return Ok(BtrfsHostCommandInvocation::Usage);
    };
    // What: refuse with usage when the program word is empty.
    // Why:  the TypeScript checks `program.length === 0` before starting it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (program.length === 0) return { kind: 'usage' };
    // ```
    if program_word.is_empty() {
        return Ok(BtrfsHostCommandInvocation::Usage);
    }
    // What: keep the program word and every word after it as the child arguments.
    // Why:  the child receives the remaining words unchanged in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [program, ...args] = words;
    // return { kind: 'run', program, args };
    // ```
    let program: String = program_word.clone();
    let argument_words: Vec<String> = words[1..].to_vec();
    return Ok(BtrfsHostCommandInvocation::Run {
        program,
        argument_words,
    });
}

/// Run the wrapper inside the caller's runtime and answer its exit status.
///
/// What:
///  `raw_words` is borrowed and both writers are borrowed mutably so the caller
///  keeps ownership of its streams;
///  the sibling returning `Result` would leave the main catch repeated in tests.
/// Why:
///  this matches the TypeScript `main` function's try/catch around the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try {
///   const [program, ...args] = process.argv.slice(2);
///   if (!program) throw new Error(usage);
///   return await runAndSummarize({ program, args });
/// } catch (caught) {
///   console.error(caughtValueText(caught));
///   return 1;
/// }
/// ```
pub async fn run_cli_awaiting<OutputWriter, ErrorWriter>(
    raw_words: &[String],
    standard_output: &mut OutputWriter,
    standard_error: &mut ErrorWriter,
) -> i32
where
    OutputWriter: AsyncWrite + Unpin,
    ErrorWriter: AsyncWrite + Unpin,
{
    // What: parse the words and run the chosen program or record the usage refusal.
    // Why:  both refusals and run failures print through the same catch below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let result;
    // try { result = await run(parse(words)); } catch (caught) { result = error(caught); }
    // ```
    let result: Result<i32, BtrfsHostCommandError> =
        match parse_btrfs_host_command_words(raw_words) {
            Ok(BtrfsHostCommandInvocation::Usage) => Err(BtrfsHostCommandError::Usage),
            Ok(BtrfsHostCommandInvocation::Run {
                program,
                argument_words,
            }) => {
                run_and_summarize_awaiting(
                    program.as_str(),
                    argument_words.as_slice(),
                    standard_output,
                    standard_error,
                )
                .await
            }
            Err(error) => Err(error),
        };
    // What: answer a successful status or print the caught sentence and answer one.
    // Why:  the TypeScript catch prints the error message and returns one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isStatus(result)) return result;
    // console.error(caughtValueText(result));
    // return 1;
    // ```
    return match result {
        Ok(status) => status,
        Err(error) => {
            let text: String = format!("{}\n", error.message());
            let written: Result<(), std::io::Error> = standard_error.write_all(text.as_bytes()).await;
            let _flushed: Result<(), std::io::Error> = standard_error.flush().await;
            let _ = written;
            return 1;
        }
    };
}

/// Build the runtime and run the wrapper on the process streams.
///
/// What:
///  returns the process status as an `i32` and hides runtime construction;
///  the sibling binary creating its own streams would duplicate the setup.
/// Why:
///  the binary entry stays a thin call to this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await main();
/// ```
pub fn run_btrfs_host_command_cli(raw_words: &[String]) -> i32 {
    // What: build a current-thread runtime with the I/O driver enabled.
    // Why:  the runner awaits pipes, the child pidfd and the drain timer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = new Runtime();
    // ```
    let runtime: tokio::runtime::Runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("{}", BtrfsHostCommandError::from_io(error).message());
            return 1;
        }
    };
    // What: run the async CLI over the process's own output streams.
    // Why:  the wrapper's contract writes child output and the summary there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return runtime.blockOn(main());
    // ```
    let standard_output = std::io::stdout();
    let standard_error = std::io::stderr();
    let mut output_writer = BlockingStreamWriter::new(standard_output.lock());
    let mut error_writer = BlockingStreamWriter::new(standard_error.lock());
    return runtime.block_on(run_cli_awaiting(
        raw_words,
        &mut output_writer,
        &mut error_writer,
    ));
}

/// Expose the usage sentence for callers that compare messages.
///
/// What:
///  returns `USAGE_MESSAGE` borrowed for the caller;
///  the sibling constant could be imported directly but this names the CLI's
///  public contract in one place.
/// Why:
///  tests and follow-up bindings read the usage text beside the parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const usage = 'usage: native-test-host-btrfs.ts <program> [words...]';
/// ```
pub fn usage_message() -> &'static str {
    // What: return the exact usage sentence.
    // Why:  the captured usage refusal compares it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return usage;
    // ```
    return USAGE_MESSAGE;
}

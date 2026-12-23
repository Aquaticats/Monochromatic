//! Process and random-token helpers shared by the production integrations.
//! Program control uses only the repository's shared process supervisor.

use std::fmt::Write as _;
use std::fs::File;
use std::io::Read;
use std::process::{
    Command,
    Output,
    Stdio,
};
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

use monochromatic_starting_and_watching_programs::the_watch_a_caller_starts_and_the_runs_that_use_it::child_watch_one_shot_run::output_watched_within;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::WatchTerms;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::StepBound;

/// Random-looking tokens from the system random device,
/// with a counter fallback.
pub struct RandomTokens {
    counter: AtomicU64,
}

impl Default for RandomTokens {
    fn default() -> Self {
        return Self {
            counter: AtomicU64::new(0),
        };
    }
}

impl RandomTokens {
    fn bytes(&self) -> [u8; 16] {
        let mut buffer: [u8; 16] = [0; 16];
        if let Ok(mut file) = File::open("/dev/urandom")
            && file.read_exact(&mut buffer).is_ok()
        {
            return buffer;
        }
        let count: u64 = self.counter.fetch_add(1, Ordering::SeqCst);
        let nanos: u128 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| return duration.as_nanos())
            .unwrap_or(0);
        let pid: u128 = u128::from(std::process::id());
        let seed: u128 = nanos ^ (pid << 64) ^ u128::from(count);
        buffer.copy_from_slice(&seed.to_be_bytes());
        return buffer;
    }

    /// One 128-bit token written as lower-case hex.
    pub fn hex_token(&self) -> String {
        let bytes: [u8; 16] = self.bytes();
        let mut text: String = String::with_capacity(32);
        for byte in bytes {
            let _written = write!(text, "{byte:02x}");
        }
        return text;
    }

    /// One UUID version 4 text from 128 random bits.
    pub fn uuid_token(&self) -> String {
        let mut bytes: [u8; 16] = self.bytes();
        bytes[6] = (bytes[6] & 0x0f) | 0x40;
        bytes[8] = (bytes[8] & 0x3f) | 0x80;
        let mut text: String = String::with_capacity(36);
        for (index, byte) in bytes.iter().enumerate() {
            if index == 4 || index == 6 || index == 8 || index == 10 {
                text.push('-');
            }
            let _written = write!(text, "{byte:02x}");
        }
        return text;
    }
}

/// Run one host command through the shared process supervisor.
pub fn run_watched_host(
    program: &str,
    args: &[String],
    deadline_milliseconds: i64,
) -> std::io::Result<Output> {
    let deadline: Duration = Duration::from_millis(
        u64::try_from(deadline_milliseconds.max(1)).unwrap_or(u64::MAX),
    );
    let mut command: Command = Command::new(program);
    command.args(args);
    command.stdin(Stdio::null());
    let terms: WatchTerms = WatchTerms {
        limit: deadline,
        cadence: Cadence::standard(),
        notices: Box::new(std::io::sink()),
        on_a_landing: false,
        connected_window: deadline,
        window_variable: "REMOTE_GATE_HOST_DEADLINE",
        message_prefix: "run_remote_gate",
    };
    return output_watched_within(
        &mut command,
        "the rented gate host command",
        "the rented gate host command",
        terms,
        true,
        StepBound::EndAt(deadline),
        None,
    );
}

//! What:
//!  The service answer check and the throwaway SSH signing key of a latency run.
//! Why:
//!  a wrapped commit sample must reach its service before timing starts,
//!  and signed fixtures sign with a disposable key in the scratch root.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { assertServiceAnswers, makeSigningKey } from './native-perf-service.ts';
//! ```

/// What:
///  `RunRequest` and `run_command` start `ssh-keygen` for the throwaway key.
/// Why:
///  no shell interprets the signing command arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from './native-perf-verification-process.ts';
/// ```
use crate::measure_git_command::{
    RunRequest,
    run_command,
};
/// What:
///  `MeasureGitError` is the shared failure returned by signing and the service answer check.
/// Why:
///  callers propagate one typed error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new Error(message);
/// ```
use crate::measure_git_error::MeasureGitError;
/// What:
///  `MonotonicClock`,
///  `TimedSetting` and `timed` ask the wrapper its service status question.
/// Why:
///  the check runs through the same wrapped timed runner as commit samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { timed } from './native-perf-git.ts';
/// ```
use crate::measure_git_git::{
    MonotonicClock,
    TimedSetting,
    timed,
};
/// What:
///  `Path` and `PathBuf` name the scratch root,
///  repositories and key files.
/// Why:
///  signing and status checks read and write only the run's scratch tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `STATUS_ARGUMENTS` is the wrapper command words that ask whether the worktree service answers.
/// Why:
///  the wrapper exits zero only when its own service responds at the derived socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATUS_ARGUMENTS = ['monochromatic-git-policy-cli', 'service', 'status'] as const;
/// ```
const STATUS_ARGUMENTS: [&str; 3] = ["monochromatic-git-policy-cli", "service", "status"];

/// What:
///  `SigningKey` holds the paths of the throwaway private key and its allowed-signers file.
/// Why:
///  the program passes both to the signed fixture repositories' Git configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SigningKey = { readonly key: string; readonly allowedSigners: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SigningKey {
    /// Path of the private signing key.
    pub key: PathBuf,
    /// Path of the SSH allowed-signers file.
    pub allowed_signers: PathBuf,
}

/// What:
///  Make a throwaway ed25519 SSH signing key and its allowed-signers file in the scratch root.
/// Why:
///  the signed scenarios measure SSH signing with a disposable key and never the person's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function makeSigningKey({ root }): Promise<{ key: string; allowedSigners: string }>
/// ```
pub async fn make_signing_key(root: &Path) -> Result<SigningKey, MeasureGitError> {
    return make_signing_key_with_program(root, "ssh-keygen").await;
}

/// What:
///  Make a throwaway signing key with a named key generator program.
/// Why:
///  controls inject a native stand-in key generator without changing this process's PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCommand({ command: program, args: ['-q', '-t', 'ed25519', '-N', '', '-C', 'perf', '-f', key], capture: true });
/// ```
pub async fn make_signing_key_with_program(
    root: &Path,
    program: &str,
) -> Result<SigningKey, MeasureGitError> {
    // What: `key` is the private key path in the scratch root.
    // Why:  no key outside the disposable root is created or read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = join(root, 'signing-key');
    // ```
    let key: PathBuf = root.join("signing-key");
    // What: `key_text` is the path string passed to ssh-keygen.
    // Why:  the command line takes text arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keyText = String(key);
    // ```
    let key_text: String = key.to_string_lossy().into_owned();
    // What: Run ssh-keygen with the reference fixed arguments.
    // Why:  a failure reaches the caller with the captured command failure message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runCommand({ command: 'ssh-keygen', args: ['-q', '-t', 'ed25519', '-N', '', '-C', 'perf', '-f', key], capture: true });
    // ```
    let request: RunRequest = RunRequest {
        program: String::from(program),
        arguments: vec![
            String::from("-q"),
            String::from("-t"),
            String::from("ed25519"),
            String::from("-N"),
            String::new(),
            String::from("-C"),
            String::from("perf"),
            String::from("-f"),
            key_text.clone(),
        ],
        cwd: None,
        clear_environment: false,
        environment: Vec::new(),
        allow_failure: false,
    };
    let _outcome = run_command(&request).await?;
    // What: Read the public key file ssh-keygen wrote beside the private key.
    // Why:  the allowed-signers file contains that public key line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const publicKey = await readFile(`${key}.pub`, 'utf8');
    // ```
    let public_path: PathBuf = PathBuf::from(format!("{key_text}.pub"));
    let public_bytes: Vec<u8> = std::fs::read(public_path)?;
    let public_key: String = String::from_utf8_lossy(public_bytes.as_slice()).into_owned();
    // What: Write the allowed-signers file with the trimmed public key.
    // Why:  Git SSH signing verifies against this disposable identity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(allowedSigners, `perf@example.invalid ${publicKey.trim()}\n`);
    // ```
    let allowed_signers: PathBuf = root.join("allowed-signers");
    let allowed_line: String = format!("perf@example.invalid {}\n", public_key.trim());
    std::fs::write(allowed_signers.as_path(), allowed_line)?;
    // What: Return both key paths to the caller.
    // Why:  enableSshSigning configures each signed fixture with them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { key, allowedSigners };
    // ```
    return Ok(SigningKey {
        key,
        allowed_signers,
    });
}

/// What:
///  Fail before measurement when a wrapped command in a repository cannot reach its service.
/// Why:
///  a service started under another name or runtime fails once here instead of every sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function assertServiceAnswers({ root, runtime, directory }): Promise<void>
/// ```
pub async fn assert_service_answers(
    root: &Path,
    runtime: &Path,
    directory: &Path,
    clock: &dyn MonotonicClock,
) -> Result<(), MeasureGitError> {
    // What: Build the wrapped status question with the run's runtime directory.
    // Why:  the wrapper must find this run's service at the socket it derives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = await timed({ root, wrapped: true, runtime, directory, arguments_: STATUS_ARGUMENTS });
    // ```
    let setting: TimedSetting = TimedSetting {
        root: root.to_path_buf(),
        wrapped: true,
        runtime: Some(runtime.to_path_buf()),
        directory: directory.to_path_buf(),
        arguments: STATUS_ARGUMENTS
            .iter()
            .map(|word| {
                return String::from(*word);
            })
            .collect::<Vec<String>>(),
        trace: None,
    };
    let answer = timed(&setting, clock).await?;
    if answer.status != Some(0) {
        // What: Build the command description printed in the failure.
        // Why:  the message says exactly what wrapper question failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const asked = `git ${STATUS_ARGUMENTS.join(' ')}`;
        // ```
        let asked: String = format!("git {}", STATUS_ARGUMENTS.join(" "));
        // What: Render the wrapper exit status,
        //  including `undefined` for a signal-ended answer.
        // Why:  the captured refusal keeps the reference status spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const statusText = String(answer.status);
        // ```
        let status_text: String = match answer.status {
            Some(code) => code.to_string(),
            None => String::from("undefined"),
        };
        // What: Build the status and stderr phrase of the failure.
        // Why:  the caller sees the wrapper's own words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ended = `status ${statusText}: ${answer.stderr}`;
        // ```
        let ended: String = format!("status {status_text}: {}", answer.stderr);
        // What: Build the complete service-answer refusal sentence.
        // Why:  it names the repository, the asked command and the wrapper answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`a wrapped commit in ${directory} cannot reach its commit service; \`${asked}\` ended with ${ended}`);
        // ```
        let message: String = format!(
            "a wrapped commit in {} cannot reach its commit service; `{asked}` ended with {ended}",
            directory.to_string_lossy()
        );
        return Err(MeasureGitError::message(message));
    }
    return Ok(());
}

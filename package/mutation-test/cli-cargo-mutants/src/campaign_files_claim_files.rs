//! What:
//!  The file operations of a numbered claim series:
//!  write a record private,
//!  publish it with one exclusive hard link,
//!  rewrite it as released and read it without following links.
//! Why:
//!  A claim file is never seen half written and the kernel lets exactly one command publish a generation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as claimFiles from './claim-files.ts';
//! ```

/// Import the typed failures used by this module.
use crate::campaign_files_errors::{
    CampaignFilesError,
    CampaignFilesToolingError,
};
/// Import the sync path helpers and injected runner types.
use crate::campaign_files_sync::{
    ProgramResult,
    SyncRunFailure,
    sync_written_path,
    sync_written_path_with_runner,
    system_sync_runner,
};
/// Import the claim record text,
/// paths and decode result.
use crate::claim_identity_record::{
    ClaimPathInput,
    ClaimRecord,
    ClaimRecordLookup,
    claim_path,
    decode_claim_record,
    encode_claim_record,
};
/// Import filesystem calls and explicit open flags.
use std::fs;
/// Import explicit open options for private claim creation.
use std::fs::OpenOptions;
/// Import the bounded read and write traits.
use std::io::{
    Read,
    Write,
};
/// Import the Unix open-flag extension and permission bits.
use std::os::unix::fs::{
    OpenOptionsExt,
    PermissionsExt,
};
/// Import the duration type passed to the sync runner.
use std::time::Duration;
/// Import the temporary file builder for private claim names.
use tempfile::NamedTempFile;

/// What:
///  `CLAIM_READ_LIMIT` is the most bytes read from one claim file.
/// Why:
///  A claim record is short and a larger or special file must not block or allocate unbounded memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claimReadLimit = 4_096;
/// ```
pub const CLAIM_READ_LIMIT: u64 = 4_096;

/// What:
///  `CLAIM_MODE` is the permission mode of a private claim file.
/// Why:
///  Only the owning user may read or write a claim before and after publication.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claimMode = 0o600;
/// ```
const CLAIM_MODE: u32 = 0o600;

/// What:
///  `ClaimFileLookup` is either a decoded claim or the gone sentinel.
/// Why:
///  A claim removed between listing and reading is a normal race rather than a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ClaimRecord | typeof claimGone;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaimFileLookup {
    /// The claim file no longer exists.
    Gone,
    /// The decoded claim record.
    Record {
        /// The record stored in the claim file.
        record: ClaimRecord,
    },
}

/// What:
///  `run_sync_runner` invokes the default sync runner through the injected-runner shape.
/// Why:
///  Every public wrapper shares one default so its deadline and diagnostics stay identical.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writePrivate({ directory, record });
/// ```
fn run_sync_runner(
    path: &str,
    runner: &mut dyn FnMut(&str, Duration) -> Result<ProgramResult, SyncRunFailure>,
) -> Result<(), CampaignFilesError> {
    // What: Hand the path and production deadline to the chosen runner.
    // Why:  The wrapper and its injecting controls differ only in the runner value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await syncWrittenPath({ path, runSync: runner });
    // ```
    return sync_written_path_with_runner(path, runner);
}

/// What:
///  `default_sync_runner()` names the production sync runner as a mutable callable.
/// Why:
///  The injecting entry points accept a mutable closure while production calls one fixed runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = runProgram;
/// ```
fn default_sync_runner() -> fn(&str, Duration) -> Result<ProgramResult, SyncRunFailure> {
    return system_sync_runner;
}

/// What:
///  `sync_directory_with_runner(directory, runner)` flushes the directory after a new name.
/// Why:
///  The published or released name must be durable before another run reads the directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await syncWrittenPath({ path: directory, runSync: runner });
/// ```
pub fn sync_directory_with_runner(
    directory: &str,
    runner: &mut dyn FnMut(&str, Duration) -> Result<ProgramResult, SyncRunFailure>,
) -> Result<(), CampaignFilesError> {
    // What: Sync the directory path through the chosen runner.
    // Why:  Claim publication and release both flush this directory entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await syncWrittenPath({ path: directory, runSync: runner });
    // ```
    return run_sync_runner(directory, runner);
}

/// What:
///  `sync_directory(directory)` flushes a claim directory through the production runner.
/// Why:
///  Callers without an injected runner use the shared supervisor and recorded deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await syncDirectory(directory);
/// ```
pub fn sync_directory(directory: &str) -> Result<(), CampaignFilesError> {
    // What: Delegate to the production sync path.
    // Why:  The production deadline and message stay in one module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await syncWrittenPath({ path: directory });
    // ```
    return sync_written_path(directory);
}

/// What:
///  `write_private_with_runner(directory, record, runner)` writes one record into a flushed private file.
/// Why:
///  The file name stays outside every numbered series until an exclusive link publishes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(path, encodeClaimRecord(record), { flag: 'wx', mode: 0o600 });
/// await syncWrittenPath({ path, runSync: runner });
/// ```
pub fn write_private_with_runner(
    directory: &str,
    record: &ClaimRecord,
    runner: &mut dyn FnMut(&str, Duration) -> Result<ProgramResult, SyncRunFailure>,
) -> Result<String, CampaignFilesError> {
    // What: Build the unique private name prefix carrying this process id.
    // Why:  The temporary file never collides with a claim generation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = `.owner-claim.tmp.${process.pid}.`;
    // ```
    let process_id: u32 = std::process::id();
    let prefix: String = format!(".owner-claim.tmp.{process_id}.");
    // What: Create the private file exclusively with the private mode.
    // Why:  Another process or call cannot reuse the same name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(directory, `${prefix}${crypto.randomUUID()}`);
    // await writeFile(path, text, { flag: 'wx', mode: 0o600 });
    // ```
    let mut private_file: NamedTempFile = tempfile::Builder::new()
        .prefix(prefix.as_str())
        .tempfile_in(directory)?;
    // What: Set the private permission bits explicitly.
    // Why:  Only the owner may read or write a claim file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mode: 0o600;
    // ```
    fs::set_permissions(private_file.path(), fs::Permissions::from_mode(CLAIM_MODE))?;
    // What: Encode the record text and write it whole.
    // Why:  The file is complete before it is flushed and published.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await handle.writeFile(encodeClaimRecord(record));
    // ```
    let text: String = encode_claim_record(record);
    private_file.as_file_mut().write_all(text.as_bytes())?;
    private_file.as_file_mut().flush()?;
    // What: Borrow the private path as text for sync and return.
    // Why:  The folder is resolved relative to the caller's directory argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = privateFile.path;
    // ```
    let path: String = private_file.path().to_string_lossy().into_owned();
    // What: Sync the written file before publication.
    // Why:  A linked claim must already hold its durable bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await syncWrittenPath({ path, runSync: runner });
    // ```
    // What: Sync the written file and propagate any refusal.
    // Why:  A failed sync leaves no private claim behind because the named temporary file removes it on drop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await syncWrittenPath({ path, runSync: runner }); } catch (error) { await unlink(path); throw error; }
    // ```
    run_sync_runner(path.as_str(), runner)?;
    // What: Keep the temporary file so the caller can link or rename its path.
    // Why:  Dropping it would remove the flushed private file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return path;
    // ```
    let (_kept_file, kept_path) = private_file.keep().map_err(|error| return error.error)?;
    return Ok(kept_path.to_string_lossy().into_owned());
}

/// What:
///  `write_private(directory, record)` writes and flushes one private claim through production sync.
/// Why:
///  Callers outside tests use the shared supervisor and recorded deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writePrivate({ directory, record });
/// ```
pub fn write_private(
    directory: &str,
    record: &ClaimRecord,
) -> Result<String, CampaignFilesError> {
    // What: Bind the production runner to a mutable callable.
    // Why:  The injecting entry point takes a mutable closure reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runner = defaultSyncRunner();
    // ```
    let mut runner = default_sync_runner();
    // What: Write the private file with that runner.
    // Why:  Production and test paths keep identical record names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await writePrivateWithRunner(directory, record, runner);
    // ```
    return write_private_with_runner(directory, record, &mut runner);
}

/// What:
///  `publish_new_with_runner(directory, target, record, runner)` publishes one generation exclusively.
/// Why:
///  `hard_link` fails with `EEXIST` when the generation already exists,
///  letting exactly one caller publish it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const privatePath = await writePrivate({ directory, record });
/// try { await link(privatePath, target); } catch (error) {
///   await unlink(privatePath); if (error.code === 'EEXIST') return false; throw error;
/// }
/// await unlink(privatePath); await syncDirectory(directory); return true;
/// ```
pub fn publish_new_with_runner(
    directory: &str,
    target: &str,
    record: &ClaimRecord,
    runner: &mut dyn FnMut(&str, Duration) -> Result<ProgramResult, SyncRunFailure>,
) -> Result<bool, CampaignFilesError> {
    // What: Write the record whole into a private file first.
    // Why:  The linked target never shows a partial record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const privatePath = await writePrivate({ directory, record });
    // ```
    let private_path: String = write_private_with_runner(directory, record, runner)?;
    // What: Try the exclusive hard link under the generation name.
    // Why:  The kernel refuses a second publication of the same number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await link(privatePath, target);
    // ```
    let linked: Result<(), std::io::Error> = fs::hard_link(private_path.as_str(), target);
    if let Err(error) = linked {
        // What: Remove the private file after a failed link.
        // Why:  No private name may remain beside the claims.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await unlink(privatePath);
        // ```
        fs::remove_file(private_path.as_str())?;
        if error.kind() == std::io::ErrorKind::AlreadyExists {
            // What: Report that another caller already created this generation.
            // Why:  Losing the exclusive link is a normal claim round outcome.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return false;
            // ```
            return Ok(false);
        }
        return Err(error.into());
    }
    // What: Remove the private name now that the target holds the bytes.
    // Why:  Only the numbered generation remains.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await unlink(privatePath);
    // ```
    fs::remove_file(private_path.as_str())?;
    // What: Flush the new directory entry before reporting publication.
    // Why:  Another run may read the generation as soon as this returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await syncDirectory(directory);
    // ```
    sync_directory_with_runner(directory, runner)?;
    // What: Report success.
    // Why:  The caller won the exclusive publication.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return Ok(true);
}

/// What:
///  `publish_new(directory, target, record)` publishes one generation through production sync.
/// Why:
///  Claim acquisition publishes every new generation with this wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await publishNew({ directory, target, record });
/// ```
pub fn publish_new(
    directory: &str,
    target: &str,
    record: &ClaimRecord,
) -> Result<bool, CampaignFilesError> {
    // What: Bind the production runner.
    // Why:  Publication uses the recorded sync deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runner = defaultSyncRunner();
    // ```
    let mut runner = default_sync_runner();
    // What: Publish through the injecting entry point.
    // Why:  One implementation serves both callers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await publishNewWithRunner({ directory, target, record, runner });
    // ```
    return publish_new_with_runner(directory, target, record, &mut runner);
}

/// What:
///  `rewrite_as_released_with_runner(directory, path, runner)` atomically tombstones a claim as released.
/// Why:
///  Renaming a flushed private record over the generation releases it in one step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const privatePath = await writePrivate({ directory, record: { kind: 'released' } });
/// try { await rename(privatePath, path); } catch (error) { await unlink(privatePath); throw error; }
/// await syncDirectory(directory);
/// ```
pub fn rewrite_as_released_with_runner(
    directory: &str,
    path: &str,
    runner: &mut dyn FnMut(&str, Duration) -> Result<ProgramResult, SyncRunFailure>,
) -> Result<(), CampaignFilesError> {
    // What: Hold the released record value.
    // Why:  The private helper encodes it as a tombstone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = { kind: 'released' };
    // ```
    let record: ClaimRecord = ClaimRecord::Released;
    // What: Write the released record into a flushed private file.
    // Why:  Renaming over the claim keeps readers from seeing a torn write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const privatePath = await writePrivate({ directory, record, runSync: runner });
    // ```
    let private_path: String = write_private_with_runner(directory, &record, runner)?;
    // What: Atomically replace the generation with the released record.
    // Why:  The newest generation stays as a tombstone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await rename(privatePath, path);
    // ```
    if let Err(error) = fs::rename(private_path.as_str(), path) {
        // What: Remove the private file on a failed rename.
        // Why:  A refused release leaves no stray temporary file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await unlink(privatePath);
        // ```
        fs::remove_file(private_path.as_str())?;
        return Err(error.into());
    }
    // What: Flush the directory after the rename.
    // Why:  The released tombstone is durable before the claim reports release.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await syncDirectory(directory);
    // ```
    sync_directory_with_runner(directory, runner)?;
    // What: Report release success.
    // Why:  The caller may take the next generation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///  `rewrite_as_released(directory, path)` tombstones a claim through production sync.
/// Why:
///  Claim release uses the shared supervisor and recorded deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rewriteAsReleased({ directory, path });
/// ```
pub fn rewrite_as_released(
    directory: &str,
    path: &str,
) -> Result<(), CampaignFilesError> {
    // What: Bind the production runner.
    // Why:  Release uses the same sync settings as publication.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runner = defaultSyncRunner();
    // ```
    let mut runner = default_sync_runner();
    // What: Rewrite through the injecting entry point.
    // Why:  The atomic steps stay in one implementation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await rewriteAsReleasedWithRunner({ directory, path, runner });
    // ```
    return rewrite_as_released_with_runner(directory, path, &mut runner);
}

/// What:
///  `read_small_text(path)` reads at most the claim limit from a non-linked path.
/// Why:
///  A named pipe with no writer must not block a claim check and a non-file reads as no claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handle = await open(path, O_RDONLY | O_NONBLOCK | O_NOFOLLOW);
/// if (!(await handle.stat()).isFile()) return '';
/// return buffer.subarray(0, bytesRead).toString('utf8');
/// ```
fn read_small_text(path: &str) -> Result<String, std::io::Error> {
    // What: Build open options with nonblocking and no-follow flags.
    // Why:  A FIFO open must return at once and a symlink must not be followed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const flags = O_RDONLY | O_NONBLOCK | O_NOFOLLOW;
    // ```
    let flags: i32 = (rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK).bits() as i32;
    let mut options = OpenOptions::new();
    options.read(true).custom_flags(flags);
    // What: Open the path without following a final symlink.
    // Why:  A linked path is not a claim this package wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = await open(path, flags);
    // ```
    let file = options.open(path)?;
    // What: Check that the opened object is a plain file.
    // Why:  A directory or FIFO reads as empty text and then as no claim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!(await handle.stat()).isFile()) return '';
    // ```
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Ok(String::new());
    }
    // What: Read at most the claim byte limit.
    // Why:  A large file cannot consume unbounded memory here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buffer = Buffer.alloc(claimReadLimit);
    // const { bytesRead } = await handle.read(buffer, 0, claimReadLimit, 0);
    // ```
    let mut buffer: Vec<u8> = Vec::new();
    let mut limited = file.take(CLAIM_READ_LIMIT);
    limited.read_to_end(&mut buffer)?;
    // What: Decode the bytes with replacement and return owned text.
    // Why:  Node decodes UTF-8 with replacement rather than failing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return buffer.subarray(0, bytesRead).toString('utf8');
    // ```
    return Ok(String::from_utf8_lossy(buffer.as_slice()).into_owned());
}

/// What:
///  `read_text_or_gone(path)` reads a claim file text or reports it gone.
/// Why:
///  A vanished claim is a normal listing race while another read failure blocks judgement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (error.code === 'ENOENT') return claimGone;
/// throw new CargoMutantsToolingError(`The claim file ${path} cannot be read ...`);
/// ```
fn read_text_or_gone(path: &str) -> Result<Option<String>, CampaignFilesError> {
    // What: Try reading the small claim text.
    // Why:  Only absence is a normal gone result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return await readSmallText(path); } catch (error) { ... }
    // ```
    return match read_small_text(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                // What: Report the vanished claim.
                // Why:  The caller treats a removed claim as a listing race.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return claimGone;
                // ```
                Ok(None)
            } else {
                // What: Refuse with the exact unreadable-claim sentence and rendered cause.
                // Why:  Whether another command works on the item cannot then be told.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw new CargoMutantsToolingError(`The claim file ${path} cannot be read (${String(error)}), ...`);
                // ```
                Err(CampaignFilesToolingError::ClaimFileUnreadable {
                    path: path.to_owned(),
                    cause: format!("Error: {error}"),
                }
                .into())
            }
        }
    };
}

/// What:
///  `read_claim_record(path)` decodes a claim file or reports it gone.
/// Why:
///  A garbage or special file in the claim series stops the caller with the file named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = await readTextOrGone(path);
/// if (text === claimGone) return claimGone;
/// const record = decodeClaimRecord(text);
/// if (record === notAClaim) throw new CargoMutantsToolingError(...);
/// return record;
/// ```
pub fn read_claim_record(path: &str) -> Result<ClaimFileLookup, CampaignFilesError> {
    // What: Read the file text or the gone marker.
    // Why:  Absence is passed back before decoding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = await readTextOrGone(path);
    // ```
    let Some(text) = read_text_or_gone(path)? else {
        return Ok(ClaimFileLookup::Gone);
    };
    // What: Decode the text as a claim record or the not-a-claim sentinel.
    // Why:  Only records this package wrote may name a live owner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = decodeClaimRecord(text);
    // ```
    return match decode_claim_record(text.as_str()) {
        ClaimRecordLookup::Record {
            record,
        } => Ok(ClaimFileLookup::Record {
            record,
        }),
        ClaimRecordLookup::NotAClaim => Err(CampaignFilesToolingError::NotAClaimFile {
            path: path.to_owned(),
        }
        .into()),
    };
}

/// What:
///  `remove_generations(directory, prefix, older)` removes older numbered files of one series.
/// Why:
///  Once a newer generation is published the older files no longer name the claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all(older.map(async (generation) => {
///   try { await unlink(claimPath({ directory, prefix, generation })); }
///   catch (error) { if (!isMissing(error)) console.error(...); }
/// }));
/// ```
pub fn remove_generations(
    directory: &str,
    prefix: &str,
    older: &[u64],
) -> Result<(), CampaignFilesError> {
    // What: Walk each older generation number in order.
    // Why:  Missing files are ignored and one failed removal does not stop the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const generation of older) { ... }
    // ```
    for generation in older {
        // What: Build the path of this older generation.
        // Why:  The series name and directory decide which file to remove.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = claimPath({ directory, prefix, generation });
        // ```
        let path: String = claim_path(&ClaimPathInput {
            directory,
            prefix,
            generation: *generation,
        });
        // What: Remove the file and ignore a removal failure like the TypeScript caller does.
        // Why:  A concurrent claimant may already have removed the stale generation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { await unlink(path); } catch (error) { if (!isMissing(error)) console.error(...); }
        // ```
        let _removal: Result<(), std::io::Error> = fs::remove_file(path.as_str());
    }
    // What: Report completion.
    // Why:  Claim acquisition continues to the held outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

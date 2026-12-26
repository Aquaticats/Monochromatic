//! The real drives of the computer the player runs on.

/// Import the parent module's drive trait and its platform helpers.
use super::*;

/// The drives of the computer the player runs on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ThisComputer implements Drives {}
/// ```
pub(crate) struct ThisComputer;

/// The real answers.
impl Drives for ThisComputer {
    /// Ask `monochromatic-fs-id`,
    /// which may start a program of the system.
    fn identity_of(
        &self,
        folder: &Path,
    ) -> Option<(String, bool)> {
        // What:     `match` picks by the outcome; `Ok` carries the answer and `Err` the failure.
        // Why:      Without an identity the mark alone recognizes the folder.
        // In TS you'd write (pseudocode):
        // ```ts
        // try { const r = resolveFsId(folder); return [r.value, r.isStable]; } catch (error) { log(error); }
        // ```
        match monochromatic_fs_id::resolve_fs_id(folder) {
            // `.to_string()` writes the identity as its text.
            Ok(resolution) => return Some((resolution.value.to_string(), resolution.is_stable())),
            Err(error) => {
                tracing::warn!(?error, folder = %folder.display(), "the drive of the folder has no identity");
                return None;
            }
        }
    }

    /// Read what is mounted,
    /// asking no volume.
    fn what_is_mounted(&self) -> Vec<u8> {
        match monochromatic_mounted_volumes::what_is_mounted() {
            Ok(mounted) => return mounted,
            Err(error) => {
                tracing::warn!(?error, "what is mounted cannot be read");
                // `Vec::new()` is an empty growable list.
                return Vec::new();
            }
        }
    }

    /// Read the system's list of mounted volumes.
    fn mounts(&self) -> Vec<MountedVolume> {
        match monochromatic_mounted_volumes::mounted_volumes(MOUNT_LIST_DEADLINE) {
            Ok(volumes) => return volumes,
            Err(error) => {
                tracing::warn!(?error, "the mounted volumes cannot be listed");
                return Vec::new();
            }
        }
    }

    /// Ask `monochromatic-fs-id` where the volume with this identity is mounted now.
    fn mounted_with(
        &self,
        identity: &str,
    ) -> Vec<PathBuf> {
        // What:     `parse::<FsId>()` reads stored text back, `<..>` naming the type wanted.
        // Why:      A record that is not an identity finds nothing, whenever it is asked.
        // In TS you'd write (pseudocode):
        // ```ts
        // const id = FsId.parse(identity);
        // ```
        let Ok(id) = identity.parse::<monochromatic_fs_id::FsId>() else {
            return Vec::new();
        };
        match monochromatic_fs_id::mount_points_of(&id, SEARCH_DEADLINE) {
            Ok(answer) => {
                if answer.found.is_empty() && !answer.unanswered.is_empty() {
                    tracing::warn!(unanswered = ?answer.unanswered, "a volume did not say which it is");
                }
                return answer.found;
            }
            Err(error) => {
                tracing::warn!(?error, "the saved drive cannot be searched for");
                return Vec::new();
            }
        }
    }
}

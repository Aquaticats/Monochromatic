//! What:
//! What the cleanup asks of Podman:
//! one image row,
//! one dangling volume,
//! the calls it makes,
//! and what a cleanup did.
//! Why:
//! The judgement and the run read Podman's answers through this one trait,
//! so both are tested against lists a test writes instead of a Podman to start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Image = { id: string; repository: string; tag: string; created: number; size: number };
//! type Volume = { name: string; created: number };
//! type Container = { id: string; imageId: string; created: number; state: string; command: string[]; name: string; imageName: string; started: number; finished: number; endRecorded: boolean; infra: boolean };
//! interface PodmanApi { images(): Image[]; containers(): Container[]; buildsRunning(deadline: Deadline): boolean; danglingVolumes(): Volume[]; imageIdOf(reference: string): string | undefined; imageExists(reference: string): boolean; removeImage(named: string[]): void; removeVolume(name: string): void; removeContainer(id: string): void }
//! type PodmanOutcome = { images: string[]; goneImages: string[]; listedImages: number; keptImages: [string, string][]; containers: string[]; keptContainers: [string, string][]; volumes: string[]; keptVolumes: [string, string][]; failures: string[] };
//! ```
/// Why a listed thing stays.
use super::kept::Kept;
/// One image row of `podman images --all` (one per tag).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Image {
    /// The image id as Podman prints it.
    pub id: String,
    /// The repository (`<none>` for an untagged image).
    pub repository: String,
    /// The tag (`<none>` for an untagged image).
    pub tag: String,
    /// The creation time in seconds from the epoch.
    pub created: i64,
    /// The id of the image this one is built on,
    /// empty when the listing names none.
    pub parent: String,
    /// The size Podman lists,
    /// the parent's bytes included.
    pub size: u64,
}

/// What:
/// What Podman says about one container at this moment:
/// its state and when its last run started and ended,
/// in seconds from the epoch.
/// Why:
/// It is asked just before a stopped container is removed,
/// and held against what the listing said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContainerNow = { state: string; started: number; finished: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContainerNow {
    /// Podman's word for the state.
    pub state: String,
    /// When the last run started.
    pub started: i64,
    /// The end Podman holds.
    pub finished: i64,
}

/// What:
/// One container row of `podman ps --all --external --format json`.
/// Why:
/// The judgement needs the image a container holds and whether the row is a Buildah working container,
/// its state and command tell that apart from a container Podman itself made,
/// and its creation time is the age the grace period is weighed against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Container = { id: string; imageId: string; created: number; state: string; command: string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Container {
    /// The container id Podman prints.
    pub id: String,
    /// The image id the container holds,
    /// truncated to the twelve characters the image listing carries.
    pub image_id: String,
    /// The creation time in seconds from the epoch.
    pub created: i64,
    /// The container's state:
    /// `storage` for an external container,
    /// or Podman's own state for a container it made.
    pub state: String,
    /// The command Podman reports:
    /// `buildah` for a working container,
    /// `storage` for another external one,
    /// or the container's own command.
    pub command: Vec<String>,
    /// The container's name.
    pub name: String,
    /// The name of the image it was made from.
    pub image_name: String,
    /// When its last run started,
    /// in seconds from the epoch.
    pub started: i64,
    /// The end Podman holds (`ExitedAt`),
    /// in seconds from the epoch,
    /// zero or less when there is none.
    pub finished: i64,
    /// Whether that end is the end of the last run (`Exited`).
    pub end_recorded: bool,
    /// Whether it is the infra container of a pod.
    pub infra: bool,
}

/// What:
/// `Container::is_working_container` says whether this row is a Buildah working container.
/// Why:
/// Podman lists external containers with state `storage`;
/// Buildah's are the ones whose command is `buildah`
/// (Podman asks Buildah whether the container's directory holds `buildah.json` in `rt.IsBuildahContainer`),
/// and a container Podman itself made has one of Podman's other states and its own command.
///
/// `Container::is_external` says that Podman did not make the row (its state is `storage`),
/// and `Container::ended_at` is the end of its last run when Podman recorded one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isWorkingContainer = (container: Container): boolean => container.state.toLowerCase() === 'storage' && container.command.length === 1 && container.command[0] === 'buildah';
/// ```
impl Container {
    /// Whether Podman itself did not make this container.
    pub fn is_external(&self) -> bool {
        return self.state.eq_ignore_ascii_case("storage");
    }

    /// The end of the last run,
    /// or none when Podman recorded none.
    /// Why both are asked:
    /// a start clears `Exited` and leaves the earlier run's `ExitedAt`.
    pub fn ended_at(&self) -> Option<i64> {
        // What: `&&` is "and", and `Some(...)` is "there is a value".
        // Why: a time of zero or before 1970 is Podman's "never".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.endRecorded && this.finished > 0 ? this.finished : undefined;
        // ```
        if self.end_recorded && self.finished > 0 {
            return Some(self.finished);
        }
        return None;
    }

    /// See the type's method in the module doc:
    /// state `storage`,
    /// with command `buildah`.
    pub fn is_working_container(&self) -> bool {
        // What: `eq_ignore_ascii_case` compares the state as text without case, and `command.len() == 1` asks for one command word.
        // Why: Podman prints the JSON state as `storage` and the table's Status column as `Storage`, so both spellings name the state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return self.state.toLowerCase() === 'storage' && self.command.length === 1 && self.command[0] === 'buildah';
        // ```
        return self.state.eq_ignore_ascii_case("storage")
            && self.command.len() == 1
            && self.command[0] == "buildah";
    }
}

/// One volume Podman reports as dangling.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Volume {
    /// The volume name.
    pub name: String,
    /// The creation time in seconds from the epoch.
    pub created: i64,
}

/// What the cleanup needs from Podman.
pub trait PodmanApi {
    /// Every image row.
    fn images(&self) -> Result<Vec<Image>, String>;
    /// Every container in any state,
    /// the external (Buildah working) ones included.
    fn containers(&self) -> Result<Vec<Container>, String>;
    /// Whether a build of this account is running now,
    /// or why that cannot be told.
    fn builds_running(
        &self,
        deadline: &monochromatic_old_leftover_removal::deadline::Deadline,
    ) -> Result<bool, String>;
    /// Every volume,
    /// mounted or not.
    /// Why:
    ///     A dry run asks which volumes would be left without a user once the containers it names are gone.
    fn all_volumes(&self) -> Result<Vec<Volume>, String>;
    /// The containers that mount a volume.
    /// Why:
    ///     A volume becomes free only when every one of them would be removed.
    fn volume_users(
        &self,
        name: &str,
    ) -> Result<Vec<Container>, String>;
    /// The volumes no container uses.
    fn dangling_volumes(&self) -> Result<Vec<Volume>, String>;
    /// The image id a reference names now,
    /// or none when it names no image.
    /// What it answers:
    /// the id the tag names at the moment of the removal,
    /// which the listing the judgement was made from may be half an hour old about.
    fn image_id_of(
        &self,
        reference: &str,
    ) -> Result<Option<String>, String>;
    /// Whether an image of this id or name exists now,
    /// or why that cannot be told.
    fn image_exists(
        &self,
        reference: &str,
    ) -> Result<bool, String>;
    /// The names an image of this id carries now,
    /// empty when it carries none.
    fn names_of(
        &self,
        id: &str,
    ) -> Result<Vec<String>, String>;
    /// The free room of the file system Podman stores on,
    /// read as the build folders' step reads its own,
    /// or none when it cannot be told.
    fn storage_room(&self) -> Option<monochromatic_old_leftover_removal::free_room::RoomBudget>;
    /// Removes one image through every reference that names it,
    /// never forcing.
    fn remove_image(
        &self,
        references: &[String],
    ) -> Result<(), String>;
    /// Removes a volume,
    /// never forcing.
    fn remove_volume(
        &self,
        name: &str,
    ) -> Result<(), String>;
    /// What Podman says now about one container it made.
    fn container_now(
        &self,
        id: &str,
    ) -> Result<ContainerNow, String>;
    /// The bytes of the files a container wrote itself.
    fn container_size(
        &self,
        id: &str,
    ) -> Result<u64, String>;
    /// Removes a container Podman made,
    /// never forcing,
    /// so Podman refuses one that runs.
    fn remove_stopped_container(
        &self,
        id: &str,
    ) -> Result<(), String>;
    /// Removes a Buildah working container,
    /// forcing it because a leftover can stay mounted after its build ended.
    fn remove_container(
        &self,
        id: &str,
    ) -> Result<(), String>;
}

/// What a cleanup did.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PodmanOutcome {
    /// Image ids removed or that would be.
    pub images: Vec<String>,
    /// Image ids that no longer existed when this run came to them,
    /// mostly untagged parents a removal of the same run took with it.
    pub gone_images: Vec<String>,
    /// How many images the list held,
    /// each counted once however many tags it has:
    /// `images`,
    /// `kept_images` and `gone_images` add up to it.
    pub listed_images: usize,
    /// Image ids kept,
    /// with the reason of each.
    pub kept_images: Vec<Kept>,
    /// How many of `images` were within the day and went because room was short.
    pub images_for_room: usize,
    /// The free-room bound those went under,
    /// zero when none did.
    pub room_bound_bytes: u64,
    /// Working container ids removed or that would be.
    pub containers: Vec<String>,
    /// Working container ids kept,
    /// with the reason of each.
    pub kept_containers: Vec<Kept>,
    /// Volumes removed or that would be.
    pub volumes: Vec<String>,
    /// Volumes kept,
    /// with the reason of each.
    pub kept_volumes: Vec<Kept>,
    /// Ids of stopped containers Podman made that were removed or would be.
    pub stopped: Vec<String>,
    /// Ids of the other containers Podman made,
    /// with the reason each stays.
    pub kept_stopped: Vec<Kept>,
    /// Whether the image list was answered at all.
    pub images_listed: bool,
    /// Whether the volume list was answered at all.
    pub volumes_listed: bool,
    /// Failures.
    pub failures: Vec<String>,
    /// Whether the run's deadline stopped the loop with judged images or volumes still to remove.
    /// Why it is its own field:
    /// a loop that stopped short is neither a failure nor a finished mechanism,
    /// and the next run judges the rest again from Podman's own lists.
    pub cut: bool,
}

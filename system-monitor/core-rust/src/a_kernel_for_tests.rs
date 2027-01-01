//! What:
//!     A folder that stands in for `/proc` and `/sys`.
//! Why:
//!     No test computer has two graphics cards,
//!     ZFS and a fan that stops when the test asks for it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class AKernel { write(file: string, text: string): void; folders: KernelFolders }
//! ```

/// Where the kernel's files are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KernelFolders } from './folders_of_the_kernel.ts';
/// ```
use crate::folders_of_the_kernel::KernelFolders;
/// The sheet readers write to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Sheet } from './sheet_of_readings.ts';
/// ```
use crate::sheet_of_readings::Sheet;
/// What:
///     `TempDir` is a new folder that is removed when its value goes away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = await mkdtemp(...); // and `rm` in `afterEach`
/// ```
use tempfile::TempDir;

/// The folder and where its two halves are.
pub struct AKernel {
    /// The whole folder.
    /// It has to live as long as the test.
    root: TempDir,
    /// `proc` and `sys` inside it.
    pub folders: KernelFolders,
}

/// The methods of the stand-in.
impl AKernel {
    /// An empty one.
    pub fn new() -> Self {
        // `env!` puts a value Cargo knows into the program when it is built: the folder of this package.
        // A test leaves nothing in the system's own folder for temporary files.
        let build = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
        std::fs::create_dir_all(&build).expect("the build folder can be made");
        let root: TempDir = TempDir::new_in(build).expect("a temporary folder");
        let folders: KernelFolders = KernelFolders {
            proc: root.path().join("proc"),
            sys: root.path().join("sys"),
        };
        return Self {
            root,
            folders,
        };
    }

    /// Writes a file like `proc/loadavg` with the folders above it.
    pub fn write(
        &self,
        file: &str,
        text: &str,
    ) {
        let path = self.root.path().join(file);
        let folder = path.parent().expect("a file is in a folder");
        std::fs::create_dir_all(folder).expect("the folder can be made");
        std::fs::write(path, text).expect("the file can be written");
    }

    /// Makes `link` lead to `to`,
    /// both inside the stand-in.
    pub fn link(
        &self,
        link: &str,
        to: &str,
    ) {
        let target = self.root.path().join(to);
        std::fs::create_dir_all(&target).expect("the folder can be made");
        std::os::unix::fs::symlink(target, self.root.path().join(link))
            .expect("the link can be made");
    }

    /// What:
    ///     Puts a file in place that keeps its reader waiting until `answer` is called,
    ///     like a device that is slow.
    ///     A "named pipe" does that:
    ///     opening it for reading waits for a writer.
    pub fn keep_waiting(
        &self,
        file: &str,
    ) {
        self.remove(file);
        rustix::fs::mknodat(
            rustix::fs::CWD,
            self.root.path().join(file),
            rustix::fs::FileType::Fifo,
            rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR,
            0,
        )
        .expect("a named pipe can be made");
    }

    /// Answers one reader of such a file,
    /// and waits for one when nobody reads yet.
    pub fn answer(
        &self,
        file: &str,
        text: &str,
    ) {
        std::fs::write(self.root.path().join(file), text).expect("the pipe takes the answer");
    }

    /// What:
    ///     Whether somebody waits for the answer of such a file.
    ///     Opened for writing without waiting,
    ///     a named pipe refuses when it has no reader.
    pub fn has_a_waiting_reader(
        &self,
        file: &str,
    ) -> bool {
        return rustix::fs::open(
            self.root.path().join(file),
            rustix::fs::OFlags::WRONLY | rustix::fs::OFlags::NONBLOCK,
            rustix::fs::Mode::empty(),
        )
        .is_ok();
    }

    /// Takes a file away.
    pub fn remove(
        &self,
        file: &str,
    ) {
        std::fs::remove_file(self.root.path().join(file)).expect("the file is there");
    }
}

/// The value of a line in this moment,
/// or `None` when it has none.
pub fn value_of(
    sheet: &Sheet,
    key: &str,
) -> Option<f64> {
    let position: usize = sheet
        .lines()
        .iter()
        .position(|line| return line.key == key)?;
    return sheet.readings()[position].map(|reading| return reading.value);
}

/// The titles of the graphs its lines start in,
/// each once.
pub fn titles_of(sheet: &Sheet) -> Vec<&str> {
    let mut titles: Vec<&str> = Vec::new();
    for line in sheet.lines() {
        if !titles.contains(&line.first_graph.title.as_str()) {
            titles.push(&line.first_graph.title);
        }
    }
    return titles;
}

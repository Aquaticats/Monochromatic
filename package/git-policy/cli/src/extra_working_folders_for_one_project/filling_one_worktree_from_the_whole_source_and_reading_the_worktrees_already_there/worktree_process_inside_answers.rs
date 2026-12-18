//! What:
//!  The answers one read of a process gives,
//!  and the words a person reads about every process that keeps a worktree.
//! Why:
//!  A caller decides by these and a person reads what a refusal says about them,
//!  which is not the syscalls that produce them:
//!  the walk and the entry points stay in `worktree_process_inside.rs`,
//!  and this file holds the shapes they answer with.
//!  They live here because that file reached the repository's line ceiling with them in it.
//!  A person has to end every process that keeps a worktree before the folder may go,
//!  so the words name every one of them and never only the first the kernel's listing handed the walk:
//!  a line that named one made a person run the same command once for each of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type WorkingFolder = 'inside' | 'open-file' | 'unreadable' | 'open-files-unreadable';
//! type WorkingProcess = { pid: number; folder: WorkingFolder; name: string };
//! type WorkingProcesses = { processes: WorkingProcess[]; madeTimeKnown: boolean };
//! ```

/// What the reads of one process showed:
/// where it works,
/// and what it holds open.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorkingFolder {
    /// It is the worktree or a folder below it.
    Inside,
    /// Its working folder is elsewhere,
    /// and it holds a file open inside the worktree.
    OpenFile,
    /// Its working folder could not be read,
    /// its mount table shows no mount of another namespace,
    /// and the process is this account's,
    /// so nothing proves it is outside the worktree.
    Unreadable,
    /// Its working folder is elsewhere,
    /// and the files it holds open could not be read,
    /// and the process is this account's,
    /// so nothing proves it holds none inside the worktree.
    OpenFilesUnreadable,
}

/// One process that keeps a worktree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkingProcess {
    /// Its process id.
    pub pid: u32,
    /// What the reads of this process showed.
    pub folder: WorkingFolder,
    /// The name the kernel shows for the program it runs,
    /// empty when the kernel showed none because the process had ended.
    /// Private because it is only ever words for a person:
    /// the answer the caller decides by does not read it.
    pub(crate) name: String,
}

impl WorkingProcess {
    /// What:
    ///  The name the kernel shows for the program this process runs,
    ///  or words saying it shows none.
    /// Why:
    ///   A number says nothing to a person,
    ///  and the program's own name is what tells them whether it could have been working in a worktree at all:
    ///  a screen locker's is obviously not,
    ///  and a shell's obviously is.
    ///  `/proc/<pid>/comm` is one file the kernel answers for a process that hides the rest
    ///  (measured on this host,
    ///  2026-11-30),
    ///  and it may also be gone by the time the words are written,
    ///  which is said rather than left as an empty bracket.
    ///  It is the kernel's name for the program and never its arguments,
    ///  so no folder a person's arguments name reaches this line:
    ///  these words are written into a record beside the person's repository.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nameText() // 'kscreenlocker_greet'
    /// ```
    fn name_text(&self) -> String {
        if self.name.is_empty() {
            return String::from("which the kernel no longer shows, having ended");
        }
        return self.name.clone();
    }
}

/// Every process that keeps a worktree,
/// in the order the kernel's listing gave them,
/// with whether the records name when the worktree they were judged against was made.
/// Why:
///  The walk answers every process the rule holds,
/// and never the first alone:
///  a person has to end all of them before the folder goes,
///  and the words below name each of them once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkingProcesses = { processes: WorkingProcess[]; madeTimeKnown: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkingProcesses {
    /// The processes that keep it,
    /// in the order the kernel's listing gave them.
    pub(crate) processes: Vec<WorkingProcess>,
    /// Whether the records name when the worktree was made,
    /// which decides the words of the two answers about a process this account could not see into.
    /// It is one fact of the reading and not a fact of a process:
    /// every process read against one worktree shares it.
    pub(crate) made_time_known: bool,
}

impl WorkingProcesses {
    /// What:
    ///  How many processes keep the worktree,
    ///  which is what a caller's own sentence around these words reads to say one or several.
    /// Why:
    ///  A report around the reason says "that program" for one process and "those programs" for several,
    ///  and only the answer knows how many it holds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// processes.count() // 2
    /// ```
    pub(crate) fn count(&self) -> usize {
        return self.processes.len();
    }

    /// What:
    ///  The words that say why these processes keep the worktree.
    /// Why:
    ///   A person reads the reason and decides,
    ///  so every process is named with its number and the program the kernel shows for it,
    ///  and the sentences those processes share are said once rather than once for each of them:
    ///  the kernel refused this account the same answers about every one of them,
    ///  and the same question about when the worktree was made decides them all.
    ///  The words give the way on:
    ///  a program that hides its working folder shows it again once it has ended,
    ///  and the notice that prints these words adds the command that removes the worktree by hand.
    ///  This command's own process is named as itself when it is the only one:
    ///  "process 4242 is working in it" about the command a person just ran says nothing to them.
    ///  Each kind of answer is said in its own sentence,
    ///  in the order that puts what the kernel showed first and what it hid after it,
    ///  and within one kind the processes keep the order the listing gave them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// processes.why() // 'process 4242 is working in it'
    /// ```
    pub fn why(&self) -> String {
        // What: the sentences written so far, one for each kind of answer any of these processes gave.
        // Why:  a set of processes may hold more than one kind, and each kind is one sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const said: string[] = [];
        // ```
        let mut said: Vec<String> = Vec::new();
        // What: the kinds of answer, in the order a person reads them: what the kernel showed first, then its refusals.
        // Why:  a certain answer about a program working there is easier to act on than a refusal, so it is said first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const folder of ['inside', 'open-file', 'open-files-unreadable', 'unreadable']) { ... }
        // ```
        for folder in [
            WorkingFolder::Inside,
            WorkingFolder::OpenFile,
            WorkingFolder::OpenFilesUnreadable,
            WorkingFolder::Unreadable,
        ] {
            // What: the processes of this answer's kind, in the order the listing gave them.
            // Why:  one sentence speaks for each kind, and it names every process of that kind.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ofThisFolder = processes.filter((one) => one.folder === folder);
            // ```
            let mut of_this_folder: Vec<&WorkingProcess> = Vec::new();
            for one in self.processes.iter() {
                if one.folder == folder {
                    of_this_folder.push(one);
                }
            }
            // What: a kind no process gave is said in no sentence.
            // Why:  a sentence about no process would say nothing a person can act on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (ofThisFolder.length === 0) continue;
            // ```
            if of_this_folder.is_empty() {
                continue;
            }
            // What: the sentence for this kind, written once for every process of it.
            // Why:  the kind decides which words are true, and the count decides how they are said.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // said.push(wordsOf(folder, ofThisFolder));
            // ```
            said.push(match folder {
                WorkingFolder::Inside => self.working_there_words(of_this_folder.as_slice()),
                WorkingFolder::OpenFile => self.open_file_words(of_this_folder.as_slice()),
                WorkingFolder::OpenFilesUnreadable => {
                    self.open_files_hidden_words(of_this_folder.as_slice())
                }
                WorkingFolder::Unreadable => self.folder_hidden_words(of_this_folder.as_slice()),
            });
        }
        // What: the sentences joined into one reason, each ending where the next begins.
        // Why:  a caller puts its own period after the whole reason, so no sentence here ends with one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return said.join('. ');
        // ```
        return said.join(". ");
    }

    /// What:
    ///  The words for the processes of this account whose working folder is the worktree or below it.
    /// Why:
    ///  A program standing there loses the folder it works in,
    ///  and the person reads which one it is:
    ///  this command itself when it is the only one,
    ///  and every other process by its number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// workingThereWords(ofThisFolder) // 'process 4242 is working in it'
    /// ```
    fn working_there_words(
        &self,
        of_this_folder: &[&WorkingProcess],
    ) -> String {
        // What: this command's own process, when it is the only one that stood there.
        // Why:  the command a person just ran is better named as itself than by a number they do not know.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ofThisFolder.length === 1 && ofThisFolder[0].pid === process.pid) return 'this command is working in it, ...';
        // ```
        if of_this_folder.len() == 1 && of_this_folder[0].pid == std::process::id() {
            return String::from(
                "this command is working in it, because it was started in that folder",
            );
        }
        // What: every process of this kind by its number, as a person reads a list.
        // Why:  one sentence names them all, so a person ends them and runs the command once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const subject = namedByNumber(ofThisFolder);
        // ```
        let subject: String = named_by_number(of_this_folder);
        // What: the verb that agrees with one process or with several.
        // Why:  "process 4242 is" and "process 4242 and process 4343 are" are both read by a person.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const verb = ofThisFolder.length === 1 ? 'is' : 'are';
        // ```
        let verb: &str = if of_this_folder.len() == 1 {
            "is"
        } else {
            "are"
        };
        // What: the one sentence that names every process of this kind.
        // Why:  what the kernel showed is the strongest answer, and it is said with no refusal around it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${subject} ${verb} working in it`;
        // ```
        return format!("{subject} {verb} working in it");
    }

    /// What:
    ///  The words for the processes whose working folder is elsewhere and which hold a file open in the worktree.
    /// Why:
    ///  A program holding a descriptor into the worktree loses the file it reads or writes when the folder goes,
    ///  however far away its working folder is,
    ///  so each of them is named by its number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openFileWords(ofThisFolder) // 'process 4242 has a file open in it, though its working folder is elsewhere'
    /// ```
    fn open_file_words(
        &self,
        of_this_folder: &[&WorkingProcess],
    ) -> String {
        // What: every process of this kind by its number, as a person reads a list.
        // Why:  one sentence names them all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const subject = namedByNumber(ofThisFolder);
        // ```
        let subject: String = named_by_number(of_this_folder);
        // What: whether the sentence speaks about one process or about several.
        // Why:  the verb and the possessive below agree with that count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const one = ofThisFolder.length === 1;
        // ```
        let one: bool = of_this_folder.len() == 1;
        // What: the verb, which one process and several do not share.
        // Why:  "process 4242 has" and "process 4242 and process 4343 have" are both read by a person.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const has = one ? 'has' : 'have';
        // ```
        let has: &str = if one { "has" } else { "have" };
        // What: the possessive that goes with that count.
        // Why:  "its working folder" about one and "their working folders" about several.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const its = one ? 'its' : 'their';
        // ```
        let its: &str = if one { "its" } else { "their" };
        // What: the noun for the working folder, which several processes make plural.
        // Why:  "its working folder is elsewhere" and "their working folders are elsewhere".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = one ? 'folder is' : 'folders are';
        // ```
        let folder: &str = if one { "folder is" } else { "folders are" };
        // What: the one sentence that names every process of this kind.
        // Why:  a descriptor into the worktree is what the sentence is about, whatever the working folder is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${subject} ${has} a file open in it, though ${its} working ${folder} elsewhere`;
        // ```
        return format!(
            "{subject} {has} a file open in it, though {its} working {folder} elsewhere"
        );
    }

    /// What:
    ///  The words for the processes whose working folder is elsewhere and whose open files this account may not read.
    /// Why:
    ///  Nothing proves such a process holds nothing in the worktree,
    ///  and the age of the worktree is the second fact that decides it,
    ///  so the words say both and give the command that shows each process to a person.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openFilesHiddenWords(ofThisFolder) // 'process 4242 (a) belongs to this account and its working folder is elsewhere, ...'
    /// ```
    fn open_files_hidden_words(
        &self,
        of_this_folder: &[&WorkingProcess],
    ) -> String {
        // What: whether the sentence speaks about one process or about several.
        // Why:  every verb and every possessive in the sentence below agrees with that count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const one = ofThisFolder.length === 1;
        // ```
        let one: bool = of_this_folder.len() == 1;
        // What: every process of this kind, by its number and the program the kernel shows for it.
        // Why:  a person has to end each of them, so each is named.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const subject = namedWithTheirPrograms(ofThisFolder);
        // ```
        let subject: String = named_with_their_programs(of_this_folder);
        // What: the verbs and possessives the count decides.
        // Why:  one sentence speaks for all of them, and it must read as one process or as several.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const belongs = one ? 'belongs' : 'belong';
        // ```
        let belongs: &str = if one { "belongs" } else { "belong" };
        // What: whose working folder the sentence is about.
        // Why:  "its" and "their" are the same fact about a different count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const its = one ? 'its' : 'their';
        // ```
        let its: &str = if one { "its" } else { "their" };
        // What: the working folder and its verb.
        // Why:  "its working folder is elsewhere" and "their working folders are elsewhere".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = one ? 'folder is' : 'folders are';
        // ```
        let folder: &str = if one { "folder is" } else { "folders are" };
        // What: the pronoun for the processes themselves.
        // Why:  "it" and "they" are the same fact about a different count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const it = one ? 'it' : 'they';
        // ```
        let it: &str = if one { "it" } else { "they" };
        // What: the verb of what a process holds open.
        // Why:  "it holds" and "they hold" are the same fact about a different count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const holds = one ? 'holds' : 'hold';
        // ```
        let holds: &str = if one { "holds" } else { "hold" };
        // What: the clause about when the processes started.
        // Why:  it is the second fact that decides the answer, and it says a different thing when no record names it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = nothingShowsTheyStartedBefore(one);
        // ```
        let start: &str = self.nothing_shows_they_started_before(one);
        // What: the command that shows each of these processes to a person.
        // Why:  the kernel refused its folder and its files, but it answers its start and its program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ps = thePsCommands(ofThisFolder);
        // ```
        let ps: String = the_ps_commands(of_this_folder);
        // What: the verbs the count decides for the command and for the program it names.
        // Why:  "one command names the program" and "two commands name the programs".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const names = one ? 'names' : 'name';
        // ```
        let names: &str = if one { "names" } else { "name" };
        // What: the noun for the program the command shows.
        // Why:  one process runs one program, and several processes run several.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const program = one ? 'program' : 'programs';
        // ```
        let program: &str = if one { "program" } else { "programs" };
        // What: the words that tell a person what to end.
        // Why:  one program or several, the sentence has to say which.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const those = one ? 'that program' : 'those programs';
        // ```
        let those: &str = if one {
            "that program"
        } else {
            "those programs"
        };
        // What: the one sentence that names every process of this kind.
        // Why:  it says what the kernel refused, what that leaves unproven, and how a person acts on it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${subject} ${belongs} to this account and ${its} working ${folder} elsewhere, but ...`;
        // ```
        return format!(
            "{subject} {belongs} to this account and {its} working {folder} elsewhere, but the kernel refuses this account the files {it} {holds} open, so nothing proves {it} {holds} none in this worktree, and {start}, so {it} may be holding one in it. {ps} {names} the {program} and when {it} started for a person to read. End {those} (unlocking the screen ends the screen locker) and run the command again"
        );
    }

    /// What:
    ///  The words for the processes whose working folder this account may not read.
    /// Why:
    ///  The kernel refused every answer that would say where such a process stands,
    ///  so the words name what it refused and what it still answers,
    ///  and give the command that shows each process's start to a person.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// folderHiddenWords(ofThisFolder) // 'process 4242 (a) belongs to this account, and hides its working folder, ...'
    /// ```
    fn folder_hidden_words(
        &self,
        of_this_folder: &[&WorkingProcess],
    ) -> String {
        // What: whether the sentence speaks about one process or about several.
        // Why:  every verb and every possessive in the sentence below agrees with that count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const one = ofThisFolder.length === 1;
        // ```
        let one: bool = of_this_folder.len() == 1;
        // What: every process of this kind, by its number and the program the kernel shows for it.
        // Why:  a person has to end each of them, so each is named.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const subject = namedWithTheirPrograms(ofThisFolder);
        // ```
        let subject: String = named_with_their_programs(of_this_folder);
        // What: the verbs and possessives the count decides.
        // Why:  one sentence speaks for all of them, and it must read as one process or as several.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const belongs = one ? 'belongs' : 'belong';
        // ```
        let belongs: &str = if one { "belongs" } else { "belong" };
        // What: the verb of hiding the folder.
        // Why:  "hides its folder" and "hide their folders" are the same fact about a different count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hides = one ? 'hides' : 'hide';
        // ```
        let hides: &str = if one { "hides" } else { "hide" };
        // What: whose working folder the sentence is about.
        // Why:  "its" and "their" are the same fact about a different count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const its = one ? 'its' : 'their';
        // ```
        let its: &str = if one { "its" } else { "their" };
        // What: the noun for the working folder, which several processes make plural.
        // Why:  "its working folder" and "their working folders".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = one ? 'folder' : 'folders';
        // ```
        let folder: &str = if one { "folder" } else { "folders" };
        // What: the pronoun for the processes as the subject of a sentence.
        // Why:  "it" and "they" are the same fact about a different count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const it = one ? 'it' : 'they';
        // ```
        let it: &str = if one { "it" } else { "they" };
        // What: the pronoun for the processes as the object of a sentence.
        // Why:  "about it shows it" and "about them shows them" are the same fact about a different count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const them = one ? 'it' : 'them';
        // ```
        let them: &str = if one { "it" } else { "them" };
        // What: the verb of standing somewhere, and the third-person s several processes do not take.
        // Why:  "where it stands" and "where they stand" are the same fact about a different count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stands = one ? 's' : '';
        // ```
        let stands: &str = if one { "s" } else { "" };
        // What: the noun for the root a process sees.
        // Why:  one process has one root, and several have several.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = one ? 'root' : 'roots';
        // ```
        let root: &str = if one { "root" } else { "roots" };
        // What: the noun for the program a process runs.
        // Why:  one process runs one program, and several processes run several.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const program = one ? 'program' : 'programs';
        // ```
        let program: &str = if one { "program" } else { "programs" };
        // What: the third-person verb of running a program, which several processes do not take.
        // Why:  "the program it runs" and "the programs they run".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const runs = one ? 's' : '';
        // ```
        let runs: &str = if one { "s" } else { "" };
        // What: the verb of holding a file open.
        // Why:  "the files it holds open" and "the files they hold open".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const holds = one ? 'holds' : 'hold';
        // ```
        let holds: &str = if one { "holds" } else { "hold" };
        // What: the noun for the mount namespace a process stands in.
        // Why:  one process has one, and several have several.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const namespace = one ? 'namespace' : 'namespaces';
        // ```
        let namespace: &str = if one { "namespace" } else { "namespaces" };
        // What: the clause about when the processes started.
        // Why:  it is the second fact that decides the answer, and it says a different thing when no record names it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = nothingShowsTheyStartedBefore(one);
        // ```
        let start: &str = self.nothing_shows_they_started_before(one);
        // What: the command that shows each of these processes to a person.
        // Why:  the kernel refused every answer that would place them, but it answers each one's start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ps = thePsCommands(ofThisFolder);
        // ```
        let ps: String = the_ps_commands(of_this_folder);
        // What: the verb of the command showing both facts, which several commands do not take the s of.
        // Why:  "one command shows" and "two commands show".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shows = one ? 'shows' : 'show';
        // ```
        let shows: &str = if one { "shows" } else { "show" };
        // What: the words that tell a person what to end.
        // Why:  one program or several, the sentence has to say which.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const those = one ? 'that program' : 'those programs';
        // ```
        let those: &str = if one {
            "that program"
        } else {
            "those programs"
        };
        // What: the one sentence that names every process of this kind.
        // Why:  it says what the kernel refused, what that leaves unproven, and how a person acts on it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${subject} ${belongs} to this account, and ${hides} ${its} working ${folder}, ...`;
        // ```
        return format!(
            "{subject} {belongs} to this account, and {hides} {its} working {folder}, so the kernel refuses this account every answer that would say where {it} stand{stands}: {its} working {folder}, {its} {root}, the {program} {it} run{runs}, the files {it} {holds} open and {its} mount {namespace}. Nothing the kernel still answers about {them} shows {them} outside this worktree, and {start}, so {it} may be working in it. What the kernel does answer is what {it} run{runs} and when {it} started, and {ps} {shows} both to a person. End {those} and run the command again; unlocking the screen ends the screen locker"
        );
    }

    /// What:
    ///  The clause that says the records do not show these processes older than the worktree.
    /// Why:
    ///  The clause is the second fact that decides a process this account could not see into,
    ///  and it says a different thing when no record names the worktree's making:
    ///  that is not the same fact as a process younger than it,
    ///  and a person reading it knows what to look at.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nothingShowsTheyStartedBefore(true) // 'nothing shows it started before this worktree was made'
    /// ```
    fn nothing_shows_they_started_before(
        &self,
        one: bool,
    ) -> &'static str {
        return match (self.made_time_known, one) {
            (true, true) => "nothing shows it started before this worktree was made",
            (true, false) => "nothing shows they started before this worktree was made",
            (false, _) => "nothing shows when this worktree was made",
        };
    }
}

/// What:
///  The processes named by their numbers,
///  as a person reads a list:
///  "process 1",
///  "process 1 and process 2",
///  or "process 1,
///  process 2 and process 3".
/// Why:
///  A number is what a person takes to `ps` or to the command that ends a program,
///  and one sentence names every process of its kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namedByNumber(ofThisFolder) // 'process 1 and process 2'
/// ```
fn named_by_number(of_this_folder: &[&WorkingProcess]) -> String {
    // What: one name for each process, in the order the listing gave them.
    // Why:  the list is what a person reads, and each name is a number they can act on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = ofThisFolder.map((one) => `process ${one.pid}`);
    // ```
    let mut names: Vec<String> = Vec::new();
    for one in of_this_folder.iter() {
        names.push(format!("process {}", one.pid));
    }
    // What: the names joined the way a person reads a list.
    // Why:  the joining is one place, so every sentence of the reason reads the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return joined(names);
    // ```
    return joined(names);
}

/// What:
///  The processes named by their numbers and the programs the kernel shows for them,
///  as "process 1 (a),
///  process 2 (b) and process 3 (c)".
/// Why:
///  A number alone says nothing about whether a program could have been working in a worktree,
///  and the kernel's name for it is the one thing it still answers about a process that hides the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namedWithTheirPrograms(ofThisFolder) // 'process 1 (a) and process 2 (b)'
/// ```
fn named_with_their_programs(of_this_folder: &[&WorkingProcess]) -> String {
    // What: one name for each process, with the program the kernel shows for it.
    // Why:  a person reads which program to end, and the name carries no argument of theirs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = ofThisFolder.map((one) => `process ${one.pid} (${one.nameText()})`);
    // ```
    let mut names: Vec<String> = Vec::new();
    for one in of_this_folder.iter() {
        names.push(format!("process {} ({})", one.pid, one.name_text()));
    }
    // What: the names joined the way a person reads a list.
    // Why:  the joining is one place, so every sentence of the reason reads the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return joined(names);
    // ```
    return joined(names);
}

/// What:
///  The `ps` command that shows each of these processes to a person,
///  as "`ps --pid 1 --format lstart=,args=` and `ps --pid 2 --format lstart=,args=`".
/// Why:
///  The kernel does not answer where such a process stands,
///  but it answers when it started and what it runs,
///  and that command is what a person reads before they decide whether to end it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// thePsCommands(ofThisFolder) // '`ps --pid 1 --format lstart=,args=` and `ps --pid 2 --format lstart=,args=`'
/// ```
fn the_ps_commands(of_this_folder: &[&WorkingProcess]) -> String {
    // What: one command for each process, in the order the listing gave them.
    // Why:  a person runs each of them, and a command names one process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commands = ofThisFolder.map((one) => `ps --pid ${one.pid} --format lstart=,args=`);
    // ```
    let mut commands: Vec<String> = Vec::new();
    for one in of_this_folder.iter() {
        commands.push(format!("`ps --pid {} --format lstart=,args=`", one.pid));
    }
    // What: the commands joined the way a person reads a list.
    // Why:  the joining is one place, so both sentences that name the command read the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return joined(commands);
    // ```
    return joined(commands);
}

/// What:
///  A list of names joined the way a person reads one:
///  "a",
///  "a and b",
///  or "a,
///  b and c".
/// Why:
///  Every sentence of a reason that names several processes joins them,
///  and one function keeps that in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// joined(['a']) // 'a'
/// joined(['a', 'b']) // 'a and b'
/// joined(['a', 'b', 'c']) // 'a, b and c'
/// ```
fn joined(names: Vec<String>) -> String {
    // What: the names, owned here so the last one can be taken off.
    // Why:  the last name is joined with "and" and every other with a comma.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = [...names];
    // ```
    let mut rest: Vec<String> = names;
    // What: the last name, and none for an empty list.
    // Why:  an empty list names nothing, and a caller that reached here named no process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const last = rest.pop();
    // if (last === undefined) return '';
    // ```
    let Some(last) = rest.pop() else {
        return String::new();
    };
    // What: one name alone is the whole list.
    // Why:  "a and" with nothing after it is not a list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (rest.length === 0) return last;
    // ```
    if rest.is_empty() {
        return last;
    }
    // What: the names before the last, joined with commas, then "and" and the last.
    // Why:  that is the way a person reads a list of three or more, and of two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${rest.join(', ')} and ${last}`;
    // ```
    return format!("{} and {last}", rest.join(", "));
}

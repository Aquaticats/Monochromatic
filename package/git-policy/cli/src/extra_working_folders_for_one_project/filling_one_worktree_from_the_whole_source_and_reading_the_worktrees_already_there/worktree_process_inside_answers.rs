//! What:
//!  The answers one read of a process gives,
//!  and the words a person reads about the processes that keep a worktree.
//! Why:
//!  A caller decides by these and a person reads what a refusal says about them,
//!  which is not the syscalls that produce them:
//!  the walk and the entry points stay in `worktree_process_inside.rs`,
//!  and this file holds the shapes they answer with.
//!  They live here because that file reached the repository's line ceiling with them in it.
//!  A person has to end the processes that keep a worktree before the folder may go,
//!  so the words name the few the wrapper knows most about,
//!  count the rest,
//!  and give one `ps` command for the ones they name:
//!  a machine whose process table holds a hundred hidden processes turned the line into a list nobody reads,
//!  and a line that named one made a person run the same command once for each of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type WorkingFolder = 'inside' | 'open-file' | 'unreadable' | 'open-files-unreadable';
//! type WorkingProcess = { pid: number; folder: WorkingFolder; name: string };
//! type WorkingProcesses = { processes: WorkingProcess[]; madeTimeKnown: boolean };
//! ```

/// Import the one bound on how many programs a message names before it counts the rest.
/// What:
///     `SHARED_PROGRAMS_NAMED` is the crate's own count of programs a printed message names,
///     written beside the same bound for paths so every list a person reads is bounded alike.
/// Why:
///     A message about programs that may work in a worktree has to name the ones a person acts on,
///     and a machine whose process table holds a hundred hidden ones would otherwise turn it into a list nobody reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SHARED_PROGRAMS_NAMED } from '../waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/how_many_programs_a_message_names';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::how_many_programs_a_message_names::SHARED_PROGRAMS_NAMED;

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
///  the words below name a few of them and count the rest,
///  and their complete list is logged once.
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
    ///  The words that say why these processes keep the worktree,
    ///  naming at most the shared bound of them and counting the others.
    /// Why:
    ///   A person reads the reason and decides,
    ///  so the processes the wrapper knows most about are named with their numbers and the programs the kernel shows,
    ///  the rest are counted,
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
        return self.words_naming_at_most(SHARED_PROGRAMS_NAMED);
    }

    /// What:
    ///  The complete list of every process that keeps the worktree,
    ///  each named once by its number and the program the kernel shows,
    ///  in the order the reason names them.
    /// Why:
    ///   The service's log keeps the whole list once even when the message a person reads names only a few,
    ///  so a person reading the journal can find every process the removal considered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// processes.allNamed() // 'process 1 (a), process 2 (b)'
    /// ```
    pub(crate) fn all_named(&self) -> String {
        // What: one name for every process, in the knowledge order the reason's sentences use.
        // Why:  the log lists every process once, and the order is stable as the reason's order is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const names: string[] = [];
        // for (const folder of folderOrder) for (const one of processes.filter((p) => p.folder === folder)) names.push(name(one));
        // ```
        let mut names: Vec<String> = Vec::new();
        for folder in [
            WorkingFolder::Inside,
            WorkingFolder::OpenFile,
            WorkingFolder::OpenFilesUnreadable,
            WorkingFolder::Unreadable,
        ] {
            for one in self.processes.iter() {
                if one.folder == folder {
                    names.push(format!("process {} ({})", one.pid, one.name_text()));
                }
            }
        }
        // What: the complete list joined as one line.
        // Why:  the service log carries the whole list once, so it is built as one string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return names.join(', ');
        // ```
        return names.join(", ");
    }

    /// What:
    ///  The words that say why these processes keep the worktree,
    ///  naming at most `limit` of them and counting the others.
    /// Why:
    ///  A person acts on the names the message gives,
    ///  and a machine with a hundred hidden processes would otherwise turn the reason into a list nobody reads,
    ///  so the caller passes the shared bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// processes.wordsNamingAtMost(5) // 'process 1 (a), process 2 (b), and 98 more belong to this account, ...'
    /// ```
    fn words_naming_at_most(
        &self,
        limit: usize,
    ) -> String {
        // What: the sentences written so far, one for each kind of answer any of these processes gave.
        // Why:  a set of processes may hold more than one kind, and each kind is one sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const said: string[] = [];
        // ```
        let mut said: Vec<String> = Vec::new();
        // What: how many programs the message may still name after the kinds already written.
        // Why:  the bound covers the whole reason, and the kinds are read from most known to least known.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let leftToName = limit;
        // ```
        let mut left_to_name: usize = limit;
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
            // Why:  one sentence speaks for each kind, and it names the process records of that kind.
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
            // What: how many processes of this kind there are in all.
            // Why:  the sentence's grammar and the count of the others follow this number, not the named part.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const total = ofThisFolder.length;
            // ```
            let total: usize = of_this_folder.len();
            // What: how many of this kind the reason may name now.
            // Why:  the whole reason names at most the shared bound, and what is left goes to the kinds after it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const namedCount = Math.min(total, leftToName);
            // ```
            let named_count: usize = total.min(left_to_name);
            // What: the bound's remaining room after this kind's named processes.
            // Why:  the next kind may name only what this one did not use.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // leftToName -= namedCount;
            // ```
            left_to_name -= named_count;
            // What: the processes of this kind the sentence names, in the listing's order.
            // Why:  a stable order lets a person read the reason twice and find the same processes named first.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const named = ofThisFolder.slice(0, namedCount);
            // ```
            let named: &[&WorkingProcess] = &of_this_folder[..named_count];
            // What: how many processes of this kind the sentence counts and does not name.
            // Why:  the message says how many others there are.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const omitted = total - namedCount;
            // ```
            let omitted: usize = total - named_count;
            // What: the sentence for this kind, written once for every process of it.
            // Why:  the kind decides which words are true, and the counts decide how they are said.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // said.push(wordsOf(folder, named, total, omitted));
            // ```
            said.push(match folder {
                WorkingFolder::Inside => self.working_there_words(named, total, omitted),
                WorkingFolder::OpenFile => self.open_file_words(named, total, omitted),
                WorkingFolder::OpenFilesUnreadable => {
                    self.open_files_hidden_words(named, total, omitted)
                }
                WorkingFolder::Unreadable => self.folder_hidden_words(named, total, omitted),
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
    /// workingThereWords(named, total, omitted) // 'process 4242 is working in it; `ps --pid 4242 --format lstart=,args=` shows its program and when it started to a person'
    /// ```
    fn working_there_words(
        &self,
        named: &[&WorkingProcess],
        total: usize,
        omitted: usize,
    ) -> String {
        // What: this command's own process, when it is the only one that stood there.
        // Why:  the command a person just ran is better named as itself than by a number they do not know.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (total === 1 && named.length === 1 && named[0].pid === process.pid) return 'this command is working in it, ...';
        // ```
        if total == 1 && named.len() == 1 && named[0].pid == std::process::id() {
            // What: the one command that shows this process's program and start to a person.
            // Why:  even the command a person just ran has a start a person may read before ending it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ps = thePsCommand(named);
            // ```
            let ps: String = the_ps_command(named);
            // What: the sentence for this command's own process.
            // Why:  its number says nothing to the person who just ran it, and the command still names its start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `this command is working in it, because it was started in that folder; ${ps} shows its program and when it started to a person`;
            // ```
            return format!(
                "this command is working in it, because it was started in that folder; {ps} shows its program and when it started to a person"
            );
        }
        // What: every process of this kind by its number, as a person reads a list.
        // Why:  one sentence names the ones worth naming, so a person ends them and runs the command once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const subject = namedByNumber(named, omitted);
        // ```
        let subject: String = named_by_number(named, omitted);
        // What: the verb that agrees with one process or with several.
        // Why:  "process 4242 is" and "process 4242 and process 4343 are" are both read by a person.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const verb = total === 1 ? 'is' : 'are';
        // ```
        let verb: &str = if total == 1 { "is" } else { "are" };
        // What: the sentence that names the processes this kind can name and counts the others.
        // Why:  what the kernel showed is the strongest answer, and it is said with no refusal around it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const base = `${subject} ${verb} working in it`;
        // ```
        let base: String = format!("{subject} {verb} working in it");
        // What: no command is added when the reason has named none of this kind.
        // Why:  a command with no process number would name nothing a person can run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (named.length === 0) return base;
        // ```
        if named.is_empty() {
            return base;
        }
        // What: the one command that shows every named process's program and start.
        // Why:  a person runs it once for all the processes the message names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ps = thePsCommand(named);
        // ```
        let ps: String = the_ps_command(named);
        // What: whether the named part holds one process or several.
        // Why:  the possessive and noun after the command agree with the named processes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const namedOne = named.length === 1;
        // ```
        let named_one: bool = named.len() == 1;
        // What: the sentence with the command for the named processes.
        // Why:  one command serves all named ones, and a person reads their starts before deciding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return namedOne ? `${base}; ${ps} shows its program and when it started to a person` : `${base}; ${ps} shows their programs and when they started to a person`;
        // ```
        return if named_one {
            format!("{base}; {ps} shows its program and when it started to a person")
        } else {
            format!("{base}; {ps} shows their programs and when they started to a person")
        };
    }

    /// What:
    ///  The words for the processes whose working folder is elsewhere and which hold a file open in the worktree.
    /// Why:
    ///  A program holding a descriptor into the worktree loses the file it reads or writes when the folder goes,
    ///  however far away its working folder is,
    ///  so the sentence names the bound's share of them by their numbers and counts the rest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openFileWords(named, total, omitted) // 'process 4242 has a file open in it, though its working folder is elsewhere; `ps --pid 4242 --format lstart=,args=` shows its program and when it started to a person'
    /// ```
    fn open_file_words(
        &self,
        named: &[&WorkingProcess],
        total: usize,
        omitted: usize,
    ) -> String {
        // What: the processes of this kind the sentence names, by their numbers, and the count of the others.
        // Why:  one sentence names the ones worth naming.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const subject = namedByNumber(named, omitted);
        // ```
        let subject: String = named_by_number(named, omitted);
        // What: whether the sentence speaks about one process or about several.
        // Why:  the verb and the possessive below agree with that count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const one = total === 1;
        // ```
        let one: bool = total == 1;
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
        // What: the sentence that names the processes this kind can name and counts the others.
        // Why:  a descriptor into the worktree is what the sentence is about, whatever the working folder is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const base = `${subject} ${has} a file open in it, though ${its} working ${folder} elsewhere`;
        // ```
        let base: String =
            format!("{subject} {has} a file open in it, though {its} working {folder} elsewhere");
        // What: no command is added when the reason has named none of this kind.
        // Why:  a command with no process number would name nothing a person can run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (named.length === 0) return base;
        // ```
        if named.is_empty() {
            return base;
        }
        // What: the one command that shows every named process's program and start.
        // Why:  a person runs it once for all the processes the message names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ps = thePsCommand(named);
        // ```
        let ps: String = the_ps_command(named);
        // What: whether the named part holds one process or several.
        // Why:  the possessive and noun after the command agree with the named processes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const namedOne = named.length === 1;
        // ```
        let named_one: bool = named.len() == 1;
        // What: the sentence with the command for the named processes.
        // Why:  one command serves all named ones, and a person reads their starts before deciding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return namedOne ? `${base}; ${ps} shows its program and when it started to a person` : `${base}; ${ps} shows their programs and when they started to a person`;
        // ```
        return if named_one {
            format!("{base}; {ps} shows its program and when it started to a person")
        } else {
            format!("{base}; {ps} shows their programs and when they started to a person")
        };
    }

    /// What:
    ///  The words for the processes whose working folder is elsewhere and whose open files this account may not read.
    /// Why:
    ///  Nothing proves such a process holds nothing in the worktree,
    ///  and the age of the worktree is the second fact that decides it,
    ///  so the words say both,
    ///  name a few with their programs,
    ///  count the rest,
    ///  and give one command that shows the named ones to a person.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openFilesHiddenWords(named, total, omitted) // 'process 4242 (a) belongs to this account and its working folder is elsewhere, ...'
    /// ```
    fn open_files_hidden_words(
        &self,
        named: &[&WorkingProcess],
        total: usize,
        omitted: usize,
    ) -> String {
        // What: whether the sentence speaks about one process or about several.
        // Why:  every verb and every possessive in the sentence below agrees with that count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const one = total === 1;
        // ```
        let one: bool = total == 1;
        // What: the processes of this kind the sentence names, with their programs, and the count of the others.
        // Why:  a person reads which programs are named, and the count says how many more there are.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const subject = namedWithTheirPrograms(named, omitted);
        // ```
        let subject: String = named_with_their_programs(named, omitted);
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
        // What: the sentence that names the programs this kind names and says how many others there are.
        // Why:  it says what the kernel refused, what that leaves unproven, and how a person acts on it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const base = `${subject} ${belongs} to this account and ${its} working ${folder} elsewhere, but the kernel refuses this account the files ${it} ${holds} open, so nothing proves ${it} ${holds} none in this worktree, and ${start}, so ${it} may be holding one in it.`;
        // ```
        let base: String = format!(
            "{subject} {belongs} to this account and {its} working {folder} elsewhere, but the kernel refuses this account the files {it} {holds} open, so nothing proves {it} {holds} none in this worktree, and {start}, so {it} may be holding one in it."
        );
        // What: the one command that shows the named processes' programs and starts, when any are named.
        // Why:  the kernel refused their folder and their files, but it answers each named one's start and program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const psClause = named.length === 0 ? '' : ` ${thePsCommand(named)} names the ${program} and when ${it} started for a person to read.`;
        // ```
        let ps_clause: String = if named.is_empty() {
            String::new()
        } else {
            // What: the one command for every process the message names.
            // Why:  a person runs it once for all of them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ps = thePsCommand(named);
            // ```
            let ps: String = the_ps_command(named);
            format!(" {ps} names the {program} and when {it} started for a person to read.")
        };
        // What: the one sentence that names the processes this kind names and counts the rest.
        // Why:  every process's way on is kept after the count, and the way on is said once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${base}${psClause} End ${those} (unlocking the screen ends the screen locker) and run the command again`;
        // ```
        return format!(
            "{base}{ps_clause} End {those} (unlocking the screen ends the screen locker) and run the command again"
        );
    }

    /// What:
    ///  The words for the processes whose working folder this account may not read.
    /// Why:
    ///  The kernel refused every answer that would say where such a process stands,
    ///  so the words name what it refused and what it still answers,
    ///  name a few with their programs,
    ///  count the rest,
    ///  and give one command that shows the named ones' starts to a person.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// folderHiddenWords(named, total, omitted) // 'process 4242 (a) belongs to this account, and hides its working folder, ...'
    /// ```
    fn folder_hidden_words(
        &self,
        named: &[&WorkingProcess],
        total: usize,
        omitted: usize,
    ) -> String {
        // What: whether the sentence speaks about one process or about several.
        // Why:  every verb and every possessive in the sentence below agrees with that count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const one = total === 1;
        // ```
        let one: bool = total == 1;
        // What: the processes of this kind the sentence names, with their programs, and the count of the others.
        // Why:  a person reads which programs are named, and the count says how many more there are.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const subject = namedWithTheirPrograms(named, omitted);
        // ```
        let subject: String = named_with_their_programs(named, omitted);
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
        // What: the sentence that names the programs this kind names and says how many others there are.
        // Why:  it says what the kernel refused, what that leaves unproven, and how a person acts on it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const base = `${subject} ${belongs} to this account, and ${hides} ${its} working ${folder}, so the kernel refuses this account every answer that would say where ${it} stand${stands}: ${its} working ${folder}, ${its} ${root}, the ${program} ${it} run${runs}, the files ${it} ${holds} open and ${its} mount ${namespace}. Nothing the kernel still answers about ${them} shows ${them} outside this worktree, and ${start}, so ${it} may be working in it.`;
        // ```
        let base: String = format!(
            "{subject} {belongs} to this account, and {hides} {its} working {folder}, so the kernel refuses this account every answer that would say where {it} stand{stands}: {its} working {folder}, {its} {root}, the {program} {it} run{runs}, the files {it} {holds} open and {its} mount {namespace}. Nothing the kernel still answers about {them} shows {them} outside this worktree, and {start}, so {it} may be working in it."
        );
        // What: the one command that shows the named processes' starts and programs, when any are named.
        // Why:  the kernel refused every answer that would place them, but it answers each named one's start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const psClause = named.length === 0 ? '' : ` What the kernel does answer is what ${it} run${runs} and when ${it} started, and ${thePsCommand(named)} shows both to a person.`;
        // ```
        let ps_clause: String = if named.is_empty() {
            String::new()
        } else {
            // What: the one command for every process the message names.
            // Why:  a person runs it once for all of them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ps = thePsCommand(named);
            // ```
            let ps: String = the_ps_command(named);
            format!(
                " What the kernel does answer is what {it} run{runs} and when {it} started, and {ps} shows both to a person."
            )
        };
        // What: the one sentence that names the processes this kind names and counts the rest.
        // Why:  every process's way on is kept after the count, and the way on is said once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${base}${psClause} End ${those} and run the command again; unlocking the screen ends the screen locker`;
        // ```
        return format!(
            "{base}{ps_clause} End {those} and run the command again; unlocking the screen ends the screen locker"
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
///  as a person reads a list,
///  followed by the count of the others when any were left out:
///  "process 1",
///  "process 1 and process 2",
///  or "process 1,
///  process 2,
///  and 3 more".
/// Why:
///  A number is what a person takes to `ps` or to the command that ends a program,
///  and one sentence names at most the shared bound and counts the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namedByNumber(named, omitted) // 'process 1 and process 2'
/// ```
fn named_by_number(
    named: &[&WorkingProcess],
    omitted: usize,
) -> String {
    // What: one name for each named process, in the order the listing gave them.
    // Why:  the list is what a person reads, and each name is a number they can act on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = named.map((one) => `process ${one.pid}`);
    // ```
    let mut names: Vec<String> = Vec::new();
    for one in named.iter() {
        names.push(format!("process {}", one.pid));
    }
    // What: the names joined the way a person reads a list, with the count of the others.
    // Why:  the joining is one place, so every sentence of the reason reads the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return listedSubject(names, omitted);
    // ```
    return listed_subject(names, omitted);
}

/// What:
///  The processes named by their numbers and the programs the kernel shows for them,
///  as "process 1 (a),
///  process 2 (b),
///  and 3 more".
/// Why:
///  A number alone says nothing about whether a program could have been working in a worktree,
///  and the kernel's name for it is the one thing it still answers about a process that hides the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namedWithTheirPrograms(named, omitted) // 'process 1 (a) and process 2 (b)'
/// ```
fn named_with_their_programs(
    named: &[&WorkingProcess],
    omitted: usize,
) -> String {
    // What: one name for each named process, with the program the kernel shows for it.
    // Why:  a person reads which program to end, and the name carries no argument of theirs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = named.map((one) => `process ${one.pid} (${one.nameText()})`);
    // ```
    let mut names: Vec<String> = Vec::new();
    for one in named.iter() {
        names.push(format!("process {} ({})", one.pid, one.name_text()));
    }
    // What: the names joined the way a person reads a list, with the count of the others.
    // Why:  the joining is one place, so every sentence of the reason reads the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return listedSubject(names, omitted);
    // ```
    return listed_subject(names, omitted);
}

/// What:
///  A list of named processes and the count of the others,
///  as "a,
///  b,
///  and 3 more",
///  or "3 other programs" when none is named.
/// Why:
///  A message names at most the shared bound and has to say how many others there are,
///  and the words that say one and several are written in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// listedSubject(['process 1'], 3) // 'process 1, and 3 more'
/// listedSubject([], 3) // '3 other programs'
/// ```
fn listed_subject(
    names: Vec<String>,
    omitted: usize,
) -> String {
    // What: the count alone when the message could name none of this kind.
    // Why:  a list with no names still has to say how many programs it is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (names.length === 0) return `${omitted} other ${omitted === 1 ? 'program' : 'programs'}`;
    // ```
    if names.is_empty() {
        // What: the noun that agrees with the count.
        // Why:  "1 other program" and "3 other programs" are both read by a person.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const noun = omitted === 1 ? 'program' : 'programs';
        // ```
        let noun: &str = if omitted == 1 { "program" } else { "programs" };
        return format!("{omitted} other {noun}");
    }
    // What: the names joined the way a person reads a list.
    // Why:  the list is what a person reads, and the joining stays one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = joined(names);
    // ```
    let mut text: String = joined(names);
    // What: the count of the processes left out, when any were.
    // Why:  a message names a few and gives the number of the others.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (omitted > 0) text += `, and ${omitted} more`;
    // ```
    if omitted > 0 {
        text.push_str(format!(", and {omitted} more").as_str());
    }
    return text;
}

/// What:
///  The one `ps` command that shows the named processes to a person,
///  as "`ps --pid 1,2 --format lstart=,args=`".
/// Why:
///  The kernel does not answer where such a process stands,
///  but it answers when it started and what it runs,
///  and one command for every named process is what a person reads before they decide whether to end them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// thePsCommand(named) // '`ps --pid 1,2 --format lstart=,args=`'
/// ```
fn the_ps_command(named: &[&WorkingProcess]) -> String {
    // What: one process number for each named process, in the order the listing gave them.
    // Why:  one `ps` command takes every named number, so the message names each process once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const numbers = named.map((one) => String(one.pid));
    // ```
    let mut numbers: Vec<String> = Vec::new();
    for one in named.iter() {
        numbers.push(one.pid.to_string());
    }
    // What: the one command that shows every named process's start and program.
    // Why:  a person runs one command for all the processes the message names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `\`ps --pid ${numbers.join(',')} --format lstart=,args=\``;
    // ```
    return format!("`ps --pid {} --format lstart=,args=`", numbers.join(","));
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

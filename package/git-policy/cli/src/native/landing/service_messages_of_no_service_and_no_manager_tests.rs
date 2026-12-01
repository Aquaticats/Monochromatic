//! Controls for the words about a session that named a place and a program and still started nothing:
//! the program,
//! both limits,
//! both ways forward,
//! and no claim about the account's manager.

use crate::service_messages::{
    DEFAULT_OPEN_FILES_COMMAND,
    LINGER_COMMAND,
    NOTHING_CHANGED,
    render,
};
use crate::service_messages_the_failures_a_person_can_meet::ClientFailure;

/// A program's path is in the words a person reads.
const PROGRAM: &str = "/usr/local/bin/monochromatic-git-policy-cli";

/// What the person reads for this failure,
/// as one place to read it.
fn words() -> String {
    return render(&ClientFailure::NoServiceAndNoManager {
        program: String::from(PROGRAM),
    });
}

/// What:
///  The sentence names the program a manager would start,
///  says that a program which cannot load its own files never starts,
///  and names both limits with the command that reads each.
/// Why:
///   These are the two facts the person can act on without a manager to ask:
///  the program can be run by hand,
///  and a start that fails names the limit on open files as the cause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(words()).toContain(PROGRAM); expect(words()).toContain(DEFAULT_OPEN_FILES_COMMAND);
/// ```
#[test]
fn the_words_name_the_program_and_both_limits() {
    let said: String = words();
    assert!(said.contains(PROGRAM), "{said}");
    assert!(
        said.contains("`ulimit -n`"),
        "the number this account gives a program is named with the command that reads it: {said}"
    );
    assert!(
        said.contains(DEFAULT_OPEN_FILES_COMMAND),
        "the number the service is given is named with the command that reads it: {said}"
    );
    assert!(
        said.contains("cannot open the files it needs to load"),
        "what a too-low limit does to a program is said plainly: {said}"
    );
}

/// What:
///  The sentence leads with the way forward that fits a session with no manager to ask,
///  and names the limit on open files after it,
///  as what the program of a manager that could not be asked may meet.
/// Why:
///   The route reaches this sentence only where no bus answered,
///  and a program that a manager starts and that cannot load leaves a start the manager reports,
///  not this state;
///  so the account's own way to a manager is what a person in this state acts on first,
///  and the limit is the second thing to look at (issue 6815).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = words();
/// expect(said.indexOf(LINGER_COMMAND)).toBeLessThan(said.indexOf('ulimit -n'));
/// ```
#[test]
fn the_way_to_a_manager_leads_and_the_limit_follows_it() {
    let said: String = words();
    let manager: Option<usize> = said.find(LINGER_COMMAND);
    let account_limit: Option<usize> = said.find("ulimit -n");
    let service_limit: Option<usize> = said.find(DEFAULT_OPEN_FILES_COMMAND);
    assert!(
        manager.is_some() && account_limit.is_some() && service_limit.is_some(),
        "the sentence names the account's own way to a manager and both limits: {said}"
    );
    assert!(
        manager < account_limit,
        "the account's own way to a manager leads, and the limit on open files follows it: {said}"
    );
    assert!(
        manager < service_limit,
        "the account's own way to a manager leads, and the limit the service is given follows it: {said}"
    );
}

/// What:
///  The sentence says the commit was not made,
///  offers the account's own way to a manager,
///  and says nothing in the repository changed.
/// Why:
///  The service is the only writer of a commit,
/// so a person who reads this must know nothing landed and that nothing of theirs moved,
/// and the reason this failure has its own words is that the manager may well be there:
///  its absence is never stated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(words()).toContain(LINGER_COMMAND); expect(words()).not.toContain('This account has no user service manager');
/// ```
#[test]
fn the_words_say_what_became_of_the_commit_and_never_call_the_manager_absent() {
    let said: String = words();
    assert!(said.contains("this commit was not made"), "{said}");
    assert!(said.contains(NOTHING_CHANGED), "{said}");
    assert!(
        said.contains(LINGER_COMMAND),
        "the account's own way to a user service manager is still offered: {said}"
    );
    assert!(
        !said.contains("This account has no user service manager"),
        "the account's manager is not called absent, because this command did not establish that: {said}"
    );
}

//! What:
//! `secret get` and `secret app-password`.
//! Why:
//! An app that starts by itself has no `secret shell` around it.
//! It keeps an app password and asks with it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const value = execFileSync('secret', ['get', 'NAME', '--with', 'database'], { input: appPassword });
//! ```

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// The password comes in and the value goes out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.stdin` and `process.stdout`.
/// ```
use std::io::{
    self,
    IsTerminal,
    Read,
    Write,
};

/// What:
/// A connection within this computer.
/// Why:
/// It is opened while this command still has its special group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Socket } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;

/// What:
/// A wrapper that overwrites its contents when they are no longer needed.
/// Why:
/// The app password and the value pass through here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

/// What:
/// Write a line of the answer and one beside it.
/// Why:
/// A reader that has gone away must not end the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark, say } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::{
    remark,
    say,
};

/// What:
/// Asking the service,
/// opening the folder and finding out who asks.
/// Why:
/// Both commands are put together from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askOn /* ... */ } from './index.ts';
/// ```
use crate::doing_what_is_asked::{
    asking_the_service::{
        ask_on,
        unexpected,
    },
    changing_a_secret::open_their_folder,
    who_started_this::{
        Starter,
        who_started_this,
    },
};

/// What:
/// App passwords and names.
/// Why:
/// A new one is made here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderOfAppPasswords } from '../keeping_secrets_in_files/app_passwords.ts';
/// ```
use crate::keeping_secrets_in_files::{
    app_passwords::FolderOfAppPasswords,
    names_of_secrets::SecretName,
};

/// What:
/// Where the hashes are.
/// Why:
/// The folder is one of those in the folder of the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderFiles } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::where_everything_is::folder_files;

/// What:
/// What an app asks and what it gets.
/// Why:
/// The password is hidden from logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer, AppRequest, Hidden, Question } from '../speaking_with_the_service/questions_and_answers.ts';
/// ```
use crate::speaking_with_the_service::questions_and_answers::{
    Answer,
    AppRequest,
    Hidden,
    Question,
};

/// What:
/// Gets one secret for the app that started this command.
/// The app password comes in like the text of a file.
/// Why:
/// On the command line every program of the computer could read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function get(connection: Socket, secret: string, appPassword: string): Promise<number>
/// ```
pub fn get(
    connection: UnixStream,
    secret: &str,
    app_password: &str,
) -> Result<i32, String> {
    if io::stdin().is_terminal() {
        return Err(String::from(
            "this is for apps, which hand over their app password; to see a secret yourself, type: secret show NAME",
        ));
    }
    let starter: Starter = who_started_this()?;
    let mut password: Zeroizing<String> = Zeroizing::new(String::new());
    if let Err(problem) = io::stdin().read_to_string(&mut password) {
        return Err(format!("the app password cannot be read: {problem}"));
    }
    let answer: Answer = ask_on(
        connection,
        &Question::ForAnApp(AppRequest {
            secret: secret.to_owned(),
            app_password: app_password.to_owned(),
            password: Hidden(password.trim_end().to_owned()),
            program: starter.program,
            label: starter.label,
        }),
    )?;
    let Answer::OneValue {
        value,
    } = answer
    else {
        return Err(unexpected(&answer));
    };
    return match io::stdout().write_all(value.0.as_bytes()) {
        Ok(()) => Ok(0),
        Err(problem) => Err(format!("the value could not be written: {problem}")),
    };
}

/// What:
/// Makes a new app password and shows it once,
/// or removes one.
/// Why:
/// The app has to keep it from then on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeAnAppPassword(name: string, remove: boolean): number
/// ```
pub fn change_an_app_password(
    typed: &str,
    remove: bool,
) -> Result<i32, String> {
    let name: SecretName = match SecretName::from_text(typed) {
        Ok(name) => name,
        Err(problem) => return Err(problem.to_string()),
    };
    let (_, folder) = open_their_folder()?;
    let passwords: FolderOfAppPasswords =
        FolderOfAppPasswords::at(folder.at(folder_files::APP_PASSWORDS));
    if remove {
        return match passwords.remove(&name) {
            Ok(true) => {
                say(&format!("The app password {name} was removed."));
                Ok(0)
            }
            Ok(false) => Err(format!("there is no app password {name}")),
            Err(problem) => Err(format!("{name} could not be removed: {problem}")),
        };
    }
    let password: Zeroizing<String> = match passwords.make_new(&name) {
        Ok(password) => password,
        Err(problem) => return Err(format!("{name} could not be saved: {problem}")),
    };
    remark(&format!(
        "The new app password {name} is shown only now. Give it to the app to keep."
    ));
    remark(&format!(
        "The rules say which app may use it, under appPasswords.{name}."
    ));
    let line: Zeroizing<String> = Zeroizing::new(format!("{}\n", *password));
    return match io::stdout().write_all(line.as_bytes()) {
        Ok(()) => Ok(0),
        Err(problem) => Err(format!(
            "{name} was made but could not be shown: {problem}; to make another one, type the same again"
        )),
    };
}

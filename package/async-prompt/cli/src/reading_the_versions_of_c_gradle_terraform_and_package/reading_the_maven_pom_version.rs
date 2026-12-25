//! What:
//! Reads a package version from `pom.xml`'s root-level `<version>` element,
//! ignoring a value that starts with `$`,
//! as Starship 1.28.0's package module does.
//! Why:
//! A Maven project's version can be a property reference,
//! which Starship refuses rather than showing unresolved text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readTheMavenPomVersion(folder: string): string | undefined;
//! ```

/// Import the borrowed path type.
/// What:
/// `Path` is a file path that belongs to someone else.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The working folder is lent in to the current-folder file reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the XML reader.
/// What:
/// `quick-xml` is a fast XML reader for Rust;
/// `Reader` reads XML events from text,
/// and `Event` names the kinds of event it yields.
/// Why:
/// Starship reads `pom.xml` event by event and only looks at the first `version` text directly inside the root element.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No XML reader is built in; a DOMParser exists in browsers.
/// ```
use quick_xml::Reader as XmlReader;
/// Import the event enum.
/// What:
/// `Event` is the enum of XML events:
/// start tags,
/// end tags,
/// text,
/// empty tags and end of file.
/// Why:
/// The depth counter reacts to start and end tags and reads text only inside a `<version>` at depth one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Event kinds are strings in an XML parser API.
/// ```
use quick_xml::events::Event as XmlEvent;

/// Import the current-folder file reader.
/// What:
/// `read_a_current_folder_file` reads a named direct file after Starship's folder scan sees it.
/// Why:
/// Starship reads `pom.xml` through `read_file_from_pwd`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readACurrentFolderFile } from './reading_a_current_folder_file.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_a_current_folder_file::read_a_current_folder_file;

/// Import the shared version cleaner.
/// What:
/// `clean_a_package_version` removes quotes,
/// trims whitespace and strips a leading `v`.
/// Why:
/// The matched version passes through Starship's shared package formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { starshipPackageVersion } from './cleaning_a_package_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::cleaning_a_package_version::starship_package_version;

/// What:
/// The manifest name Starship reads for a Maven project,
/// from Starship v1.28.0 `src/modules/package.rs:226`.
/// Why:
/// The file is looked up by this exact direct name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POM_XML_FILE_NAME = 'pom.xml';
/// ```
const POM_XML_FILE_NAME: &str = "pom.xml";

/// What:
/// The element name Starship reads at depth one,
/// from Starship v1.28.0 `src/modules/package.rs:233-244`.
/// Why:
/// The project version is a direct child of the root element.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VERSION_ELEMENT_NAME = 'version';
/// ```
const VERSION_ELEMENT_NAME: &str = "version";

/// What:
/// The first character of a Maven property reference,
/// from Starship v1.28.0 `src/modules/package.rs:246-250`.
/// Why:
/// Starship refuses a version text starting with this character rather than showing an unresolved property.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROPERTY_REFERENCE_START = '$';
/// ```
const PROPERTY_REFERENCE_START: &str = "$";

/// What:
/// Reads the version from `pom.xml` in the working folder.
/// Why:
/// This getter sits after `Chart.yaml` and before `meson.build` in Starship's package order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheMavenPomVersion(folder: string): string | undefined
/// ```
pub fn read_the_maven_pom_version(working_folder: &Path) -> Option<String> {
    // What:
    // The current-folder read returns `Option<String>`, and `?` ends with `None` when the file is absent or unreadable.
    // Why:
    // Starship's `read_file_from_pwd("pom.xml")?` gives no version without the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileContents = readACurrentFolderFile(working_folder, 'pom.xml');
    // if (fileContents === undefined) return undefined;
    // ```
    let file_contents: String =
        read_a_current_folder_file(working_folder, POM_XML_FILE_NAME)?;
    // What:
    // `XmlReader::from_str(&file_contents)` makes a reader over the text.
    // Why:
    // The reader yields tags and text in document order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = new XmlReader(fileContents);
    // ```
    let mut reader = XmlReader::from_str(&file_contents);
    // What:
    // `reader.config_mut().trim_text(true)` asks the reader to trim whitespace around text events.
    // Why:
    // Starship trims text so a version element's content is clean.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reader.trimText = true;
    // ```
    reader.config_mut().trim_text(true);
    // What:
    // `Vec::new()` creates an empty growable byte buffer the reader reuses for each event;
    // its sibling `[u8; N]` has a fixed size and cannot hold an arbitrary tag.
    // Why:
    // `read_event_into` writes each event into this buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buffer = new Uint8Array();
    // ```
    let mut buffer: Vec<u8> = Vec::new();
    // What:
    // `in_version` remembers whether the current element is a root-level `version`;
    // `depth` counts open elements to tell depth one from deeper ones.
    // Why:
    // Only a root-level `<version>` names the project version, not a dependency's version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let inVersion = false;
    // let depth = 0;
    // ```
    let mut in_version: bool = false;
    let mut depth: usize = 0;
    // What:
    // `loop` reads one event at a time until a version text or the end of the file.
    // Why:
    // Starship's reader walks events in order and returns at the first qualifying version text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) {
    // ```
    loop {
        // What:
        // `reader.read_event_into(&mut buffer)` reads the next event into the buffer,
        // returning `Result<Event, Error>`.
        // Why:
        // Each event tells the depth and whether text is inside a version element.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const event = reader.nextEvent();
        // ```
        let event = reader.read_event_into(&mut buffer);
        // What:
        // `Ok(XmlEvent::Eof)` means the document ended without a version text, so the reader stops.
        // Why:
        // Nothing more can be found.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (event === undefined) break;
        // ```
        if let Ok(XmlEvent::Eof) = event {
            break;
        }
        // What:
        // `event` is matched against the event kinds;
        // `Ok(XmlEvent::Start(tag))` handles an opening tag,
        // `Ok(XmlEvent::End(_tag))` a closing tag,
        // `Ok(XmlEvent::Text(text))` text,
        // `Err(_error)` a parse error that stops the loop,
        // and any other event is ignored.
        // Why:
        // The depth changes only on start and end tags, and only the text inside a version element matters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (event.kind) { case 'start': ... case 'end': ... case 'text': ... case 'error': break; }
        // ```
        match event {
            Ok(XmlEvent::Start(tag)) => {
                // What:
                // `depth == 1` tests that this start tag is directly inside the root element,
                // and `tag.name().as_ref() == VERSION_ELEMENT_NAME.as_bytes()` tests its name.
                // Why:
                // Starship reads only a root-level `<version>` element.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // inVersion = depth === 1 && tag.name === 'version';
                // ```
                in_version = depth == 1 && tag.name().as_ref() == VERSION_ELEMENT_NAME;
                // What:
                // `depth += 1` descends one level.
                // Why:
                // Later tags are one level deeper.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // depth += 1;
                // ```
                depth += 1;
            }
            Ok(XmlEvent::End(_tag)) => {
                // What:
                // `in_version = false` ends any version element still open,
                // and `depth -= 1` climbs back one level.
                // Why:
                // The text that follows an ended tag belongs to another element.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // inVersion = false;
                // depth -= 1;
                // ```
                in_version = false;
                depth = depth.saturating_sub(1);
            }
            Ok(XmlEvent::Text(text)) if in_version => {
                // What:
                // `text.as_ref()` borrows the text as bytes;
                // `starts_with(PROPERTY_REFERENCE_START.as_bytes())` tests for a leading `$`.
                // Why:
                // Starship refuses a property reference instead of showing unresolved text.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (text.startsWith('$')) return undefined;
                // ```
                if text.as_ref().starts_with(PROPERTY_REFERENCE_START) {
                    return None;
                }
                // What:
                // `text.as_ref()` lends the event's text as a borrowed `&str`.
                // Why:
                // The version is read as text.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const versionText = text;
                // ```
                let version_text: &str = text.as_ref();
                // What:
                // `Some(starship_package_version(&version_text))` returns the cleaned owned version.
                // Why:
                // The caller receives the value Starship's shared formatter prints.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return starshipPackageVersion(versionText);
                // ```
                return Some(starship_package_version(version_text));
            }
            Ok(_other_event) => {
                // Other events (comments, declarations, empty tags and non-version text) change nothing.
                // Why:
                // The depth stays the same and no version text is read.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // // ignore
                // ```
            }
            Err(_error) => {
                // What:
                // A parse error ends the walk without a version.
                // Why:
                // Starship logs the error and breaks, giving no version from a malformed document.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // break;
                // ```
                break;
            }
        }
    }
    return None;
}

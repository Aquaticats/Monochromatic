//! What:
//!     Decides which refusing classes one line holds and builds the findings of a branch's text.
//! Why:
//!     Every classifier works on one line,
//!     and a finding prints its place and class
//!     and never the matched text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // branch-scan.ts
//! ```

/// What:
///     The location type and place-printing readers of branch additions.
/// Why:
///     A finding carries a location and prints its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locationText, pathOf, type ScannedText } from './branch-scan-additions.ts';
/// ```
use crate::additions::{
    ScanLocation,
    ScannedText,
    location_text,
    path_of,
};
/// What:
///     The version-4 and version-6 address classifiers.
/// Why:
///     One line holds the address class when either classifier answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsIpv4Address, holdsIpv6Address } from './branch-scan-addresses.ts';
/// ```
use crate::addresses::{
    holds_ipv4_address,
    holds_ipv6_address,
};
/// What:
///     The identifier shape reader and its words and provider hosts.
/// Why:
///     The machine-identifier class reads shapes,
///     name words and host names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsAMachineIdentifierWord, holdsAProviderMachineHostName, identifierShapesIn } from './branch-scan-identifiers.ts';
/// ```
use crate::identifiers::{
    IdentifierShape,
    IdentifierShapeInLine,
    holds_a_machine_identifier_word,
    holds_a_provider_machine_host_name,
    identifier_shapes_in,
};
/// What:
///     The kept-listing classifier and place matcher.
/// Why:
///     The kept-listing class is decided once for the branch's additions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAListingPlace, keptListingsIn } from './branch-scan-kept-listings.ts';
/// ```
use crate::kept_listings::{
    kept_listings_in,
    place_holds_a_kept_listing,
};
/// What:
///     The key material classifier.
/// Why:
///     One line holds the key class when key material or an ephemeral name stands there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsKeyMaterial } from './branch-scan-keys.ts';
/// ```
use crate::keys::holds_key_material;
/// What:
///     The live label classifier.
/// Why:
///     A line holds the live-machine-label class when it names a listed machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsALiveName } from './branch-scan-live-names.ts';
/// ```
use crate::live_names::holds_a_live_name;
/// What:
///     The project and account shape and word classifiers.
/// Why:
///     A line holds the project-or-account class from both readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsAProjectOrAccountShape, holdsAProjectOrAccountWord } from './branch-scan-projects-and-accounts.ts';
/// ```
use crate::projects_and_accounts::{
    holds_a_project_or_account_shape,
    holds_a_project_or_account_word,
};

/// What:
///     One kind of finding a scan refuses.
/// Why:
///     A scan prints the class's name and never the text behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefusingClass = 'live-machine-label' | 'address' | 'machine-identifier' | 'project-or-account' | 'key' | 'kept-listing';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefusingClass {
    /// A label the listing holds.
    LiveMachineLabel,
    /// An address a machine answered on.
    Address,
    /// A provider's identifier of a machine,
    /// image,
    /// volume or key.
    MachineIdentifier,
    /// A project's or an account's own identifier.
    ProjectOrAccount,
    /// A key,
    /// its digest,
    /// a private key header or an ephemeral key name.
    Key,
    /// One line of a listing kept in the branch.
    KeptListing,
}

/// What:
///     The printed spelling of each refusing class.
/// Why:
///     Findings and reports name every class with the rule's own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // RefusingClass is a union of string literals in TypeScript.
/// ```
impl RefusingClass {
    /// What:
    ///     The class name as findings and reports print it.
    /// Why:
    ///     Every printed line uses the rule's own words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class.as_str(); // 'machine-identifier'
    /// ```
    pub fn as_str(&self) -> &'static str {
        return match self {
            RefusingClass::LiveMachineLabel => "live-machine-label",
            RefusingClass::Address => "address",
            RefusingClass::MachineIdentifier => "machine-identifier",
            RefusingClass::ProjectOrAccount => "project-or-account",
            RefusingClass::Key => "key",
            RefusingClass::KeptListing => "kept-listing",
        };
    }
}

/// What:
///     What a scan found at one place:
///     its class and location.
/// Why:
///     A finding carries no matched text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Finding = { readonly class: RefusingClass; readonly location: ScanLocation };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Finding {
    /// Which class the finding is.
    pub class: RefusingClass,
    /// Where the finding stands.
    pub location: ScanLocation,
}

/// What:
///     The suffixes a test file's own name ends with.
/// Why:
///     A made-up value a test file defines as a constant may stand in a branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_FILE_SUFFIXES = ['.test.cjs', '.test.js', '.test.mjs', '.test.mts', '.test.ts', '.test.tsx'];
/// ```
const TEST_FILE_SUFFIXES: [&str; 6] = [
    ".test.cjs",
    ".test.js",
    ".test.mjs",
    ".test.mts",
    ".test.ts",
    ".test.tsx",
];

/// What:
///     The prefixes a fixture's or stand-in's own name starts with.
/// Why:
///     A fixture holds made-up answers of a provider's shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_FILE_PREFIXES = ['fixture.', 'stand-in-'];
/// ```
const FIXTURE_FILE_PREFIXES: [&str; 2] = ["fixture.", "stand-in-"];

/// What:
///     Whether a file's own name says it holds made-up values.
/// Why:
///     An identifier's shape cannot tell a provider's value from a test's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isATestOrFixtureFile('src/list.unit.test.ts'); // true
/// ```
fn is_a_test_or_fixture_file(path: &str) -> bool {
    let base = match path.rsplit('/').next() {
        Some(found) => found,
        None => path,
    };
    for suffix in TEST_FILE_SUFFIXES {
        if base.ends_with(suffix) {
            return true;
        }
    }
    for prefix in FIXTURE_FILE_PREFIXES {
        if base.starts_with(prefix) {
            return true;
        }
    }
    return false;
}

/// What:
///     Whether a line defines a made-up identifier constant in a test file.
/// Why:
///     A test file's own definition is no finding,
///     while a recorded answer still is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// definesAConstantInATestFile({ line, path: 'a.test.ts', shapes });
/// ```
fn defines_a_constant_in_a_test_file(
    line: &str,
    path: &str,
    shapes: &[IdentifierShapeInLine],
) -> bool {
    if !is_a_test_or_fixture_file(path) {
        return false;
    }
    let first_shape = match shapes.first() {
        Some(shape) => shape,
        None => return false,
    };
    let assignment = match line.find('=') {
        Some(found) => found,
        None => return false,
    };
    return assignment < first_shape.at;
}

/// What:
///     Which of the refusing classes one line holds.
/// Why:
///     A line may hold more than one class,
///     and each stands once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refusingClassesInLine({ line, liveNames: [], path: 'README.md' });
/// ```
pub fn refusing_classes_in_line(
    line: &str,
    live_names: &[String],
    path: &str,
) -> Vec<RefusingClass> {
    let mut classes: Vec<RefusingClass> = Vec::new();
    if holds_a_live_name(line, live_names) {
        classes.push(RefusingClass::LiveMachineLabel);
    }
    if holds_ipv4_address(line) || holds_ipv6_address(line) {
        classes.push(RefusingClass::Address);
    }
    let shapes = identifier_shapes_in(line);
    let exempt = defines_a_constant_in_a_test_file(line, path, shapes.as_slice());
    if !exempt {
        let names_an_identifier = holds_a_machine_identifier_word(line);
        let mut holds_an_identifier_shape = !shapes.is_empty() && names_an_identifier;
        let mut holds_a_thirty_two_hex_shape = false;
        for shape in shapes.as_slice() {
            if shape.shape == IdentifierShape::Uuid {
                holds_an_identifier_shape = true;
            }
            if shape.shape == IdentifierShape::ThirtyTwoHex {
                holds_a_thirty_two_hex_shape = true;
            }
        }
        if holds_a_provider_machine_host_name(line) || holds_an_identifier_shape {
            classes.push(RefusingClass::MachineIdentifier);
        }
        let names_a_project_identifier =
            holds_a_thirty_two_hex_shape && holds_a_project_or_account_word(line);
        if holds_a_project_or_account_shape(line) || names_a_project_identifier {
            classes.push(RefusingClass::ProjectOrAccount);
        }
    }
    if holds_key_material(line) {
        classes.push(RefusingClass::Key);
    }
    return classes;
}

/// What:
///     Every label a listing holds,
///     in both forms a branch may write it in.
/// Why:
///     The listing prints the bare label and the provider's side prefixes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nameFormsOf({ names: ['yd-01'] }); // ['yd-01', 'mvm-yd-01']
/// ```
fn name_forms_of(names: &[String]) -> Vec<String> {
    let mut forms: Vec<String> = Vec::new();
    for name in names {
        if name.is_empty() {
            continue;
        }
        forms.push(name.clone());
        forms.push(format!("mvm-{name}"));
    }
    return forms;
}

/// What:
///     Everything one branch's text reports,
///     one finding for each place and class.
/// Why:
///     The kept-listing class is decided once for the branch,
///     and each finding keeps its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// findingsIn({ additions, liveNames });
/// ```
pub fn findings_in(
    additions: &[ScannedText],
    live_names: &[String],
) -> Vec<Finding> {
    let forms = name_forms_of(live_names);
    let listing_places = kept_listings_in(additions);
    let mut findings: Vec<Finding> = Vec::new();
    for addition in additions {
        let line_path = path_of(&addition.location);
        let classes = refusing_classes_in_line(addition.text.as_str(), forms.as_slice(), line_path);
        for class in classes {
            findings.push(Finding {
                class,
                location: addition.location.clone(),
            });
        }
        if place_holds_a_kept_listing(&addition.location, listing_places.as_slice()) {
            findings.push(Finding {
                class: RefusingClass::KeptListing,
                location: addition.location.clone(),
            });
        }
    }
    return findings;
}

/// What:
///     What a finding prints in place of a live machine's label.
/// Why:
///     A file name may itself hold the label the scan reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MASK_OF_A_LIVE_LABEL = "[a live machine's label]";
/// ```
const MASK_OF_A_LIVE_LABEL: &str = "[a live machine's label]";

/// What:
///     A text with every live machine's label replaced by the mask.
/// Why:
///     The printed finding carries no label of a live machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// maskedTextOf({ text: 'zz-live-one-build.log', names: ['zz-live-one'] });
/// ```
fn masked_text_of(
    names: &[String],
    text: &str,
) -> String {
    let mut masked = String::from(text);
    for name in names {
        if name.is_empty() {
            continue;
        }
        masked = masked.replace(name.as_str(), MASK_OF_A_LIVE_LABEL);
    }
    return masked;
}

/// What:
///     The one line a scan prints for a finding.
/// Why:
///     It prints the place,
///     class and kind of place,
///     and masks live labels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// formatFinding({ finding, liveNames: [] }); // 'a.log:3\taddress'
/// ```
pub fn format_finding(
    finding: &Finding,
    live_names: &[String],
) -> String {
    let place = masked_text_of(live_names, location_text(&finding.location).as_str());
    if let ScanLocation::AddedLine {
        path: _path,
        line: _line,
    } = &finding.location
    {
        return format!("{place}\t{}", finding.class.as_str());
    }
    if let ScanLocation::TreeLine {
        path: _path,
        line: _line,
    } = &finding.location
    {
        return format!("{place}\t{}\tin the tree", finding.class.as_str());
    }
    let kind = if let ScanLocation::NewFileName {
        path: _path,
    } = &finding.location
    {
        "new file name"
    } else {
        "commit message"
    };
    return format!("{place}\t{}\t{kind}", finding.class.as_str());
}

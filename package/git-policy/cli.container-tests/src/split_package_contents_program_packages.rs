//! What:
//!  The package names a lifted package may not depend on,
//!  and the path a file writes the program crate's name by.
//! Why:
//!  A lifted package stands alone only when its manifest names neither the
//!  program's own package nor a folded crate,
//!  and its files write no program crate path.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-what-the-program-may-take.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { programPackagesIn } from './the-crate-split-rounds-left-what-the-program-may-take.ts';
//! ```

/// Import the package name prefix shared by lifted libraries.
/// What:
///  `PACKAGE_NAME_PREFIX` is the `monochromatic-` prefix every folded package name carries.
///  The sibling constant in the manifest grammar names the same prefix;
///  this one stands beside the lifted library naming helpers.
/// Why:
///  Reusing the shared constant keeps the prefix in one place for package names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PACKAGE_NAME_PREFIX } from './the-crate-split-rounds-left-names-of-a-lifted-package.ts';
/// ```
use crate::split_lifted_crate_names_library_names::PACKAGE_NAME_PREFIX;
/// Import the manifest package-name reader.
/// What:
///  `package_name_of` reads the first `name` of the manifest's own `[package]` table.
///  The sibling manifest dependency readers do not answer the package declaration.
/// Why:
///  The program's own package name comes from its manifest rather than a typed copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { packageNameOf } from './the-crate-split-rounds-left-path-dependencies-in-a-manifest.ts';
/// ```
use crate::split_manifest_syntax::package_name_of;
/// Import serde traits so captured answers compare and serialize directly.
/// What:
///  `Serialize` and `Deserialize` map the optional and list fields of the typed answer.
///  The sibling `serde_json::Value` would lose the field types.
/// Why:
///  The captured corpus stores the TypeScript answer as JSON,
///  and typed fields keep callers on the public record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramPackages = {
///   readonly programPackage?: string;
///   readonly programCratePath?: string;
///   readonly programPackages: readonly string[];
/// };
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// The character a crate name writes a hyphen with in a Rust path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HYPHEN_IN_A_NAME = '-';
/// ```
const HYPHEN_IN_A_NAME: char = '-';
/// The character a Rust path writes in a crate name's place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNDERSCORE_IN_A_PATH = '_';
/// ```
const UNDERSCORE_IN_A_PATH: &str = "_";
/// The separator a Rust path names another crate's item with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATH_SEPARATOR = '::';
/// ```
const PATH_SEPARATOR: &str = "::";

/// What:
///  The forbidden package names,
///  the Rust crate path and the program's own declared package name.
/// Why:
///  A lifted package check reads all three facts from one manifest answer,
///  and absent optional fields stay absent in captured JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramPackages = {
///   readonly programPackage?: string;
///   readonly programCratePath?: string;
///   readonly programPackages: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgramPackages {
    /// The program's own package name when its manifest declares one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// programPackage?: string;
    /// ```
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program_package: Option<String>,
    /// The path a Rust file writes the program crate's name by when the package is known.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// programCratePath?: string;
    /// ```
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program_crate_path: Option<String>,
    /// The program package followed by every folded crate's package name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// programPackages: readonly string[];
    /// ```
    pub program_packages: Vec<String>,
}

/// What:
///  Read the packages a lifted package may not depend on from the program manifest and folded list.
/// Why:
///  A lifted package's manifest and files are checked against names read from the
///  program's own manifest and the plan's decision rather than typed copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programPackagesIn({ text, folded }: { text: string; folded: readonly string[] })
///   : { programPackage?: string; programCratePath?: string; programPackages: readonly string[] }
/// ```
pub fn program_packages_in(
    text: &str,
    folded: &[String],
) -> ProgramPackages {
    // The program's own package name, when the manifest declares one.
    let found: Option<String> = package_name_of(text);
    // What: `program_package` is the declared name or the refusal of an undeclared manifest.
    // Why: The TypeScript reader returns no crate path and an empty package list when no name stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programPackage = packageNameOf({ text }).name;
    // if (programPackage === undefined) return { programPackages: [] };
    // ```
    let program_package: String = match found {
        Some(name) => name,
        None => {
            return ProgramPackages {
                program_package: None,
                program_crate_path: None,
                program_packages: Vec::new(),
            };
        }
    };
    // The crate identifier a Rust path writes the program package by.
    let identifier: String = program_package.replace(HYPHEN_IN_A_NAME, UNDERSCORE_IN_A_PATH);
    // The complete crate path prefix files write to name the program crate.
    let program_crate_path: String = format!("{identifier}{PATH_SEPARATOR}");
    // The program package followed by one package name for each folded crate.
    let mut program_packages: Vec<String> = Vec::new();
    program_packages.push(program_package.clone());
    for one in folded {
        program_packages.push(format!("{PACKAGE_NAME_PREFIX}{one}"));
    }
    return ProgramPackages {
        program_package: Some(program_package),
        program_crate_path: Some(program_crate_path),
        program_packages,
    };
}

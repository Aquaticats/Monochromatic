//! Writes the precompiled builtin rules and their name sidecar from the rule text.
//!
//! What:
//!  reads `package/forbidden-strings/cli/data/builtin-rules.txt`,
//!  compiles it with the scanner's own `compile_rules`,
//!  and writes the serialized set plus one section-name line per rule beside it.
//! Why:
//!  the scanner embeds those two files instead of compiling the baseline in every build;
//!  one Pants target regenerates them from the rules,
//!  and the scanner's `builtin_precompiled` test fails when they are stale.
//! Gotcha:
//!  run it with `pants --no-pantsd export-codegen //package/forbidden-strings/cli:generate.precompiled`.
//!  The scanner this program is built from embeds the old files,
//!  which does no harm:
//!  only the rule text is read here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { names, set } = compileRules(await readFile(rules)); await writeFile(bin, set.toBytes()); await writeFile(sidecar, names.join('\n'));
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///  The scanner's compiler of a rule text.
/// Why:
///  The test that guards the written files compiles with the same function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compileRules } from 'forbidden-strings';
/// ```
use forbidden_strings::compile_rules;
/// What:
///  `Error` is what every error type offers.
/// Why:
///  Each step that fails here ends the program with one sentence,
///  whatever its own error type is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new Error(`read ${path}: ${error}`);
/// ```
use std::error::Error;
/// What:
///  A path to a file or folder.
/// Why:
///  The data folder is found from this crate's own folder,
///  so the program works from any working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;

/// Compiles the committed rule text and writes both committed files derived from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function main(): Promise<void>
/// ```
fn main() -> Result<(), Box<dyn Error>> {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/data");
    let rules_path = data.join("builtin-rules.txt");
    let precompiled_path = data.join("builtin-rules-precompiled.bin");
    let names_path = data.join("builtin-rules-names.txt");

    let rule_text = std::fs::read_to_string(&rules_path)
        .map_err(|error| return format!("read {}: {error}", rules_path.display()))?;
    let compiled = compile_rules(&rule_text)
        .map_err(|error| return format!("compile the builtin rules: {error}"))?;
    let bytes = compiled
        .set
        .to_bytes()
        .map_err(|error| return format!("serialize the builtin rules: {error}"))?;
    std::fs::write(&precompiled_path, &bytes)
        .map_err(|error| return format!("write {}: {error}", precompiled_path.display()))?;

    // One line per rule in compiled order: the section name, or an empty line for a rule without one.
    let mut names_text = String::new();
    for name in &compiled.names {
        names_text.push_str(name.as_deref().unwrap_or(""));
        names_text.push('\n');
    }
    std::fs::write(&names_path, &names_text)
        .map_err(|error| return format!("write {}: {error}", names_path.display()))?;

    println!(
        "wrote {} ({} bytes) and {} ({} bytes) from {} rules",
        precompiled_path.display(),
        bytes.len(),
        names_path.display(),
        names_text.len(),
        compiled.names.len(),
    );
    return Ok(());
}

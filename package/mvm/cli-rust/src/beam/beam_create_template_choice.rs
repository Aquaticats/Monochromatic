//! What:
//!     Splits stored templates into fresh and expired,
//!     sweeps expired ones and chooses the boot template.
//! Why:
//!     A create with no recipe lock still removes expired dev-tools templates and boots the newest fresh one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/stored-cloud-images/stored-image-lifetime.ts and stored-image-choice.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` trims as `String.prototype.trim` trims.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Failed template removal words are quoted trimmed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = text.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the create text helpers and provider masking.
/// What:
///     `js_number` formats a count,
///     `mask_beam_text` masks provider identifiers and addresses,
///     and `StoredImage`,
/// `TemplateRecord` and `stored_image_of_record` carry the listed templates.
///     Their sibling is the quota wording module.
/// Why:
///     The sweep and choice print today's words and never quote an identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maskBeamText } from './backend/beam-command-runner.ts';
/// ```
use crate::beam::beam_create_template_reading::{
    StoredImage,
    TemplateRecord,
    stored_image_of_record,
};
/// Import names this module uses below.
/// What:
///     The line below brings the named items of one module into this file.
/// Why:
///     The code below calls them under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: import { name } from './module.ts';
/// ```
use crate::beam::beam_create_text::js_number;
/// Import names this module uses below.
/// What:
///     The line below brings the named items of one module into this file.
/// Why:
///     The code below calls them under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: import { name } from './module.ts';
/// ```
use crate::reading_words_and_printing::masking_addresses_and_identifiers::mask_beam_text;

/// Import one Beam command answer.
/// What:
///     `ProgramAnswer` holds a removal call's status and streams.
///     Its sibling is the removal failure sentence this module builds.
/// Why:
///     A failed template removal is worded from this answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamAnswer } from './backend/beam-command-runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// How long a stored dev-tools template may be used,
/// in milliseconds:
/// 24 hours,
/// copied from `STORED_IMAGE_LIFETIME_MS` in `package/mvm/cli/src/backend/stored-cloud-images/stored-image-lifetime.ts:38`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STORED_IMAGE_LIFETIME_MS = 86_400_000;
/// ```
const STORED_IMAGE_LIFETIME_MS: f64 = 86_400_000.0;

/// Split the stored templates at one moment into fresh and expired.
/// What:
///     `fn stored_images_at` keeps only mvm's templates with a finite made-at time,
///     marks those 24 hours old or older expired,
///     sorts the fresh ones newest first with ties by name,
///     and keeps expired ones in listing order.
///     Its sibling is today's `storedImagesAt`.
/// Why:
///     A create chooses the newest fresh template and sweeps the expired ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedImagesAt({ images, nowMs }) { ... }
/// ```
fn stored_images_at(
    images: &[StoredImage],
    now_ms: f64,
) -> (Vec<StoredImage>, Vec<StoredImage>) {
    // What: mvm's templates whose made-at time could be read.
    // Why:  a template without a time is neither fresh nor expired.
    let mut owned: Vec<StoredImage> = Vec::new();
    for image in images {
        if image.made_by_mvm && image.made_at_ms.is_finite() {
            owned.push(StoredImage {
                name: image.name.clone(),
                made_by_mvm: image.made_by_mvm,
                made_at_ms: image.made_at_ms,
                digest: image.digest.clone(),
            });
        }
    }
    // What: templates 24 hours old or older, in listing order.
    // Why:  the sweep removes these.
    let mut expired: Vec<StoredImage> = Vec::new();
    // What: templates under 24 hours old.
    // Why:  a create may boot the newest of these.
    let mut fresh: Vec<StoredImage> = Vec::new();
    for image in owned {
        if now_ms - image.made_at_ms >= STORED_IMAGE_LIFETIME_MS {
            expired.push(image);
        } else {
            fresh.push(image);
        }
    }
    fresh.sort_by(|left, right| {
        if left.made_at_ms != right.made_at_ms {
            match right.made_at_ms.partial_cmp(&left.made_at_ms) {
                Some(order) => return order,
                None => return std::cmp::Ordering::Equal,
            }
        }
        return left.name.cmp(&right.name);
    });
    return (fresh, expired);
}

/// Describe how old one stored template is in today's words.
/// What:
///     `fn stored_image_age_words` prints minutes,
///     hours or days since the template was made.
///     Its sibling is today's `storedImageAgeWords`.
/// Why:
///     The template choice note names the chosen template and its age.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedImageAgeWords({ image, nowMs }) { ... }
/// ```
fn stored_image_age_words(
    image: &StoredImage,
    now_ms: f64,
) -> String {
    if !image.made_at_ms.is_finite() {
        return String::from("of unknown age");
    }
    let elapsed_ms: f64 = (now_ms - image.made_at_ms).max(0.0);
    let minutes: f64 = (elapsed_ms / 60_000.0).floor();
    if minutes < 1.0 {
        return String::from("less than a minute old");
    }
    if minutes < 60.0 {
        let minutes_text: String = js_number(minutes);
        let suffix: &str = if minutes == 1.0 { "" } else { "s" };
        return format!("{minutes_text} minute{suffix} old");
    }
    let hours: f64 = (minutes / 60.0).floor();
    if hours < 24.0 {
        let hours_text: String = js_number(hours);
        let suffix: &str = if hours == 1.0 { "" } else { "s" };
        return format!("{hours_text} hour{suffix} old");
    }
    let days: f64 = (hours / 24.0).floor();
    let days_text: String = js_number(days);
    let suffix: &str = if days == 1.0 { "" } else { "s" };
    return format!("{days_text} day{suffix} old");
}

/// Read one template listing answer into the sweep and the chosen template.
/// What:
///     `pub(crate) fn plan_templates` removes each expired dev-tools template through
///     the given remover and answers the boot template and every info line it prints,
///     or the note naming why Beam's plain image is booted.
///     Its sibling is today's `readBeamTemplatesAt` with `beamBootImageOf` when no recipe lock exists.
/// Why:
///     A plain create with no recipe lock still sweeps and may boot an account's stored template.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function planTemplates(records) { ... }
/// ```
pub(crate) fn plan_templates(
    records: &[TemplateRecord],
    now_ms: f64,
    remove_template: &dyn Fn(&str) -> Result<(), String>,
) -> (Option<String>, Vec<String>) {
    // What: the stored views of every listed template.
    // Why:  the lifetime rules split them into fresh and expired.
    let mut images: Vec<StoredImage> = Vec::with_capacity(records.len());
    for record in records {
        images.push(stored_image_of_record(record));
    }
    // What: the split at this create's moment.
    // Why:  the sweep removes expired templates and the choice takes the newest fresh one.
    let (fresh, expired) = stored_images_at(images.as_slice(), now_ms);
    // What: info lines this template phase prints, in order.
    // Why:  every removed or unremoved expired template prints one line before the choice note.
    let mut lines: Vec<String> = Vec::new();
    for expired_image in expired.iter() {
        match remove_template(expired_image.name.as_str()) {
            Ok(()) => {
                lines.push(format!(
                    "removed the expired dev-tools template {}",
                    expired_image.name
                ));
            }
            Err(reason) => {
                lines.push(format!(
                    "could not remove the expired dev-tools template {}: {reason}",
                    expired_image.name
                ));
            }
        }
    }
    // What: the newest fresh template, when one stands.
    // Why:  a create with no recipe digest still boots the newest fresh template.
    let Some(chosen) = fresh.first() else {
        // What: why no template is used.
        // Why:  an expired listing reads differently from an empty one.
        let why: &str = if !expired.is_empty() {
            "every stored dev-tools template is 24 hours old or older"
        } else {
            "no dev-tools template is stored"
        };
        lines.push(format!(
            "{why}, and no chromapm.lock.json was found to make one from, so this create boots Beam's plain Ubuntu image and starts no bake"
        ));
        return (None, lines);
    };
    lines.push(format!(
        "booting the stored Beam dev-tools template {} ({})",
        chosen.name,
        stored_image_age_words(chosen, now_ms),
    ));
    return (Some(chosen.name.clone()), lines);
}

/// Build today's failure words for a template removal that failed or timed out.
/// What:
///     `pub(crate) fn remove_template_failure` masks the answer's streams and names the template.
///     Its sibling is today's `removeBeamTemplateRecord` error sentence.
/// Why:
///     The sweep logs why an expired template stayed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeTemplateFailure({ answer, name }) { ... }
/// ```
pub(crate) fn remove_template_failure(
    answer: &ProgramAnswer,
    name: &str,
) -> String {
    // What: both streams masked, empty when nothing was written.
    // Why:  the sentence quotes the command's words masked.
    let combined: String = format!("{}{}", answer.stderr, answer.stdout);
    let said: String = mask_beam_text(trim_javascript(combined.as_str()));
    // What: how the removal command ended.
    // Why:  a timeout and an exit status read differently.
    let how: String = if answer.timed_out {
        String::from("did not finish before its deadline")
    } else {
        match answer.status {
            Some(status) => format!("exited {status}"),
            None => String::from("exited undefined"),
        }
    };
    if said.is_empty() {
        return format!("the beam command for removing template {name} {how}");
    }
    return format!("the beam command for removing template {name} {how}: {said}");
}

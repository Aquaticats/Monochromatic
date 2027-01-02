//! What:
//!     Which providers have machines that cannot meet a need a job declares,
//!     and the refusal for a job sent to one provider by name.
//! Why:
//!     A need a provider lacks leaves it out before anything is rented;
//!     every answer comes from the one provider table in `provider_offers.rs`.

/// Import the provider tables and their lookup.
/// What:
///     `PROVIDERS` is the one table of provider offers and `offers_of` finds one row by backend word;
///     `SYSTEM_NEED_RELEASES` and `PROVIDER_UBUNTU_RELEASES` are the package-system need releases
///     and the default image release of Beam and Beam's container.
/// Why:
///     This file reads provider offers and never branches on a provider's name,
///     and the system rule compares releases from the same table file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROVIDER_UBUNTU_RELEASE, SYSTEM_NEED } from './provider-systems.ts';
/// ```
use super::provider_offers::{
    PROVIDER_UBUNTU_RELEASES,
    PROVIDERS,
    PROVIDERS_OF_RUN_COMMIT,
    SYSTEM_NEED_RELEASES,
    offers_of,
};

/// What:
///     `fn release_order(release: &str) -> u32` turns a release word such as `26.04`
///     into its year and month as one unsigned `u32` integer (its siblings are `u64`,
///     `usize` and `i32`).
/// Why:
///     The system rule compares `26.04` against `24.04` as numbers;
///     the release words stay text in the tables,
///     and a number is taken only where they are compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const releaseOrder = (release: string): number => Number(release.replace('.', ''));
/// ```
fn release_order(release: &str) -> u32 {
    // What: `release.replace('.', "")` copies the release word without its dot as an owned `String`
    //       (not a borrowed `&str`, because the replaced text is new).
    // Why:  the four remaining digits are read as one number for the comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const digits = release.replace('.', '');
    // ```
    let digits: String = release.replace('.', "");
    // What: `.parse()` reads the digits as an unsigned `u32` (siblings `u64`, `usize`, `i32`),
    //       and `.unwrap_or(0)` substitutes zero if parsing fails.
    // Why:  comparing year and month as one number orders `26.04` after `24.04`,
    //       and a failed parse of a table constant is outside every comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number: number = Number(digits);
    // ```
    let number: u32 = digits.parse().unwrap_or(0);
    // What: `return number;` hands the ordering number back to the comparison.
    // Why:  the caller compares two release ordering numbers directly.
    return number;
}

/// What:
///     `fn is_system_need(need: &str) -> bool` says whether a need word names a package-system need
///     in `SYSTEM_NEED_RELEASES`.
/// Why:
///     Only a package-system need is answered by the system release tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSystemNeed = (need: string): boolean => SYSTEM_NEED.has(need);
/// ```
fn is_system_need(need: &str) -> bool {
    // What: `for` reads each `(system_need, release)` pair in the need table,
    //       skipping the release field with `_release`.
    // Why:  one exact word match says this is a package-system need.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [systemNeed, release] of SYSTEM_NEED_RELEASES) { ... }
    // ```
    for (system_need, _release) in SYSTEM_NEED_RELEASES {
        // What: `*system_need == need` compares the borrowed `&str` text behind `system_need`
        //       with the caller's word.
        // Why:  only the exact need word names that need.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (systemNeed === need) { ... }
        // ```
        if *system_need == need {
            // What: `return true;` answers that the word is a package-system need.
            // Why:  the caller takes the system branch.
            return true;
        }
    }
    // What: `return false;` answers that no system row names the word.
    // Why:  the caller takes the virtual-machine row branch.
    return false;
}

/// What:
///     `fn system_need_reason(need: &str, provider: &str) -> Option<String>`
///     gives the refusal sentence when the provider's default image is older than the need asks,
///     or `None` when it meets the need or no table shows its image.
/// Why:
///     `providers_without_the_need` and `providers_that_meet_a_need` ask the same rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemNeedReason(need: string, provider: string): string | undefined { ... }
/// ```
fn system_need_reason(
    need: &str,
    provider: &str,
) -> Option<String> {
    // What: `let mut wanted: Option<&str> = None;` starts the wanted release slot empty.
    //       `Option` is Rust's maybe type (siblings `Result<T, E>` and a plain `T`);
    //       `None` is its absent case and `&str` is a borrowed text view (sibling `String`),
    //       because the release text lives in the table for the whole program.
    // Why:  a need word no table row names has no wanted release and answers `None` below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let wanted: string | undefined = undefined;
    // ```
    let mut wanted: Option<&str> = None;
    for (system_need, release) in SYSTEM_NEED_RELEASES {
        if *system_need == need {
            // What: `Some(*release)` wraps the borrowed release text as the present case of `Option`.
            // Why:  keep the least release this need asks for.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // wanted = release;
            // ```
            wanted = Some(*release);
        }
    }
    // What: `wanted?` unwraps the `Option` when it is `Some` and returns `None` early when it is `None`;
    //       the `?` propagation operator (sibling of an `if let` or `match` chain) does both in one step.
    // Why:  an unknown need word is answered as meeting the need.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (wanted === undefined) return undefined;
    // ```
    let wanted_release = wanted?;
    let mut release: Option<&str> = None;
    for (system_provider, provider_release) in PROVIDER_UBUNTU_RELEASES {
        if *system_provider == provider {
            // What: `Some(*release)` wraps this provider's default image release.
            // Why:  keep the release only for Beam and Beam's container.
            release = Some(*provider_release);
        }
    }
    // What: `release?` propagates the absent case the same way.
    // Why:  a provider no release row names is answered as meeting the need.
    let provider_release = release?;
    // What: `release_order(provider_release) >= release_order(wanted_release)` asks whether the
    //       provider's release is at least the wanted release.
    // Why:  a provider whose image meets the need is not left out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (releaseOrder(providerRelease) >= releaseOrder(wantedRelease)) return undefined;
    // ```
    if release_order(provider_release) >= release_order(wanted_release) {
        return None;
    }
    // What: `let need_words: &str` is the borrowed text a person reads for this need
    //       (a `&str`, not an owned `String`, because both choices are static text).
    // Why:  `pinned-tools` reads as `pinned tools` while the other needs read as their own word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const needWords = need === 'pinned-tools' ? 'pinned tools' : need;
    // ```
    let need_words: &str = if need == "pinned-tools" {
        "pinned tools"
    } else {
        need
    };
    // What: `Some(format!(...))` builds the refusal sentence as an owned `String`
    //       and wraps it as the present case of `Option`.
    // Why:  the two releases and need words are filled into today's one-sentence refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${provider} was left out because the job needs the ${needWords}, and its image runs Ubuntu ${providerRelease} while that need wants Ubuntu ${wantedRelease}`;
    // ```
    return Some(format!(
        "{provider} was left out because the job needs the {need_words}, and its image runs Ubuntu {provider_release} while that need wants Ubuntu {wanted_release}"
    ));
}

/// Those of some providers whose machines cannot meet every need of a job,
/// each with a sentence saying why,
/// in the order the providers came in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// providersWithoutTheNeed({ needs: ['kvm'], providers: ['beam', 'gcloud'] }); // Map { 'beam' => '...' }
/// ```
#[must_use]
pub fn providers_without_the_need(
    needs: &[&str],
    providers: &[&str],
) -> Vec<(String, String)> {
    // What: `Vec::new()` starts an empty list of name-and-sentence pairs.
    // Why:  JS Map keeps first-insertion order, which a list of pairs keeps too.
    let mut lacking: Vec<(String, String)> = Vec::new();
    for provider in providers {
        for need in needs {
            // What: `let Some(row) = ... else { continue; }` skips a word no
            //       row names; `offers_of` looks the row up in the table.
            // Why:  a word no provider names is papered over by no rule.
            let Some(row) = offers_of(provider) else {
                continue;
            };
            // What: `let mut sentence: Option<String> = None;` starts this need's sentence empty;
            //       `Option` holds either a wrapped owned `String` or `None`, and is used because
            //       both the static lacks table and the computed system rule may answer.
            // Why:  a need no rule answers leaves the slot absent and is skipped below.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let sentence: string | undefined = undefined;
            // ```
            let mut sentence: Option<String> = None;
            for (needed, reason) in row.lacks {
                if needed != need {
                    continue;
                }
                // What: `Some(String::from(*reason))` copies the static borrowed sentence into an owned
                //       `String` (sibling `&str`) and wraps it as the present case of `Option`.
                // Why:  both rules answer with one owned sentence type.
                sentence = Some(String::from(*reason));
            }
            if sentence.is_none() {
                sentence = system_need_reason(need, provider);
            }
            // What: `let Some(reason) = sentence else { continue; };` takes the sentence out of its
            //       present case or skips a need that has none.
            // Why:  a provider that meets the need is never added to the lacking list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (sentence === undefined) continue;
            // const reason = sentence;
            // ```
            let Some(reason) = sentence else {
                continue;
            };
            // What: update an existing provider's sentence in place, keeping
            //       its position, or append it for the first time.
            // Why:  a later need's sentence replaces an earlier one, as JS Map.set does.
            let mut replaced = false;
            for (name, stored) in &mut lacking {
                if name == provider {
                    // What: `reason.clone()` duplicates the owned `String` so the loop can keep using `reason`.
                    // Why:  this branch updates the stored sentence, then the append branch is skipped.
                    *stored = reason.clone();
                    replaced = true;
                    break;
                }
            }
            if !replaced {
                lacking.push((String::from(*provider), reason));
            }
        }
    }
    // What: hand back the pairs in insertion order.
    // Why:  a refusal and a pass-over print them in that order.
    return lacking;
}

/// The words a refusal uses for the providers that meet one need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// PROVIDERS_THAT_MEET_A_NEED.get('kvm'); // '--backend gcloud, ...'
/// ```
fn providers_that_meet_a_need(need: &str) -> String {
    // What: gather `--backend <name>` for every row whose `meets` lists this need.
    // Why:  the table's row order is the order the refusal lists providers.
    let mut words: Vec<String> = Vec::new();
    for row in PROVIDERS {
        // What: `let meets: bool` holds whether this provider's machines meet the need;
        //       `bool` is Rust's true-or-false type, `system_need_reason(need, row.name).is_none()`
        //       asks the system rule, and `row.meets.contains(&need)` asks the static virtual-machine row.
        // Why:  system needs come from the release tables while virtual-machine needs come from the row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const meets = isSystemNeed(need)
        //   ? PROVIDERS_OF_RUN_COMMIT.includes(row.name) && systemNeedReason(need, row.name) === undefined
        //   : row.meets.includes(need);
        // ```
        let meets: bool = if is_system_need(need) {
            PROVIDERS_OF_RUN_COMMIT.contains(&row.name)
                && system_need_reason(need, row.name).is_none()
        } else {
            row.meets.contains(&need)
        };
        if meets {
            words.push(format!("--backend {}", row.name));
        }
    }
    // What: join words with `, ` and put ` and ` before the last one.
    // Why:  today's sentence has no comma before its final `and`.
    let mut sentence = String::new();
    for (index, word) in words.iter().enumerate() {
        if index > 0 {
            if index + 1 == words.len() {
                sentence.push_str(" and ");
            } else {
                sentence.push_str(", ");
            }
        }
        sentence.push_str(word);
    }
    // What: an empty sentence means no row meets this need.
    // Why:  the caller skips an empty sentence and falls back to `other providers`.
    return sentence;
}

/// Refuses a job sent to one provider by name when its machines cannot meet a need the job declares,
/// before anything is rented.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseANeedTheProviderLacks({ needs: ['kvm'], provider: 'beam' });
/// ```
pub fn refuse_a_need_the_provider_lacks(
    needs: &[&str],
    provider: &str,
) -> Result<(), String> {
    // What: ask the need rule about this one provider and read the sentence.
    // Why:  the first part of today's refusal names the need this provider lacks.
    let lacking: Vec<(String, String)> = providers_without_the_need(needs, &[provider]);
    let mut reason: Option<&str> = None;
    for (name, sentence) in &lacking {
        if name == provider {
            reason = Some(sentence);
            break;
        }
    }
    // What: `let Some(reason) = reason else { return Ok(()); }` returns quietly
    //       when this provider lacks nothing.
    // Why:  a provider that can run the job is not refused.
    let Some(reason_text) = reason else {
        return Ok(());
    };
    // What: the first declared need whose sentence is non-empty.
    // Why:  today's rule picks the first such need in the caller's order,
    //       even when the reason above came from a later need.
    let mut can_meet: Option<String> = None;
    for need in needs {
        let sentence: String = providers_that_meet_a_need(need);
        if !sentence.is_empty() {
            can_meet = Some(sentence);
            break;
        }
    }
    // What: `unwrap_or` uses `other providers` when no need listed any provider.
    // Why:  the refusal always names some way to run the job.
    let can_meet_text: String = match can_meet {
        Some(listed) => listed,
        None => String::from("other providers"),
    };
    // What: `Err(format!(...))` builds today's full refusal sentence.
    // Why:  a caller reading it learns which need failed and where it can run.
    return Err(format!(
        "nothing was rented: {reason_text}; {can_meet_text} have machines that meet it"
    ));
}

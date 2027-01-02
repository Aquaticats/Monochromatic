//! What:
//!     Which providers have machines that cannot meet a need a job declares,
//!     and the refusal for a job sent to one provider by name.
//! Why:
//!     A need a provider lacks leaves it out before anything is rented;
//!     every answer comes from the one provider table in `provider_offers.rs`.

/// Import the provider table and its lookup.
/// What:
///     `PROVIDERS` is the one table of provider offers and `offers_of` finds one row by backend word.
/// Why:
///     This file reads provider offers and never branches on a provider's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WHY_A_PROVIDER_LACKS_A_NEED, PROVIDERS_THAT_MEET_A_NEED } from './provider_offers.ts';
/// ```
use super::provider_offers::{
    PROVIDERS,
    offers_of,
};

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
            for (needed, reason) in row.lacks {
                if needed != need {
                    continue;
                }
                // What: update an existing provider's sentence in place, keeping
                //       its position, or append it for the first time.
                // Why:  a later need's sentence replaces an earlier one, as JS Map.set does.
                let mut replaced = false;
                for (name, stored) in &mut lacking {
                    if name == provider {
                        *stored = String::from(*reason);
                        replaced = true;
                        break;
                    }
                }
                if !replaced {
                    lacking.push((String::from(*provider), String::from(*reason)));
                }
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
        if row.meets.contains(&need) {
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

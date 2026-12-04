//! What:
//!  The boot-units write's own words:
//!  its `--checkout` and the two flags that change what it does,
//!  read one invocation at a time.
//! Why:
//!  The words a mode takes are read in the file that names them,
//!  and the four modes beside it already fill
//!  `handler_mode_arguments_option_reads.rs` to the file-size limit,
//!  so this mode's reading stands in a file of its own rather than in the
//!  file every other mode shares.
//!  A flag is a choice rather than a value,
//!  and a word the mode does not take
//!  is refused rather than read as one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const request = parseWriteBootUnits(['--checkout', '/home/user/Monochromatic', '--print']);
//! ```

use super::handler_mode_argument_refusals::ArgumentRefusal;
use super::handler_mode_arguments_requests::WriteBootUnitsRequest;
use super::handler_mode_words::{
    CHECKOUT_OPTION,
    PRINT_OPTION,
    REPLACE_OPTION,
};
use std::path::PathBuf;

/// What:
///  Read a boot-units write's checkout and its two flags,
///  each given once and in any order.
/// Why:
///   The checkout is the folder whose path the units' lines name,
///  and `--print` and `--replace` are the person's choices rather than values,
///  so the checkout must be a path and is taken once,
///  a repeated option would leave which one was meant,
///  and a word the mode does not take is refused rather than read as that
///  choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const request = parseWriteBootUnits(['--checkout', '/home/user/Monochromatic', '--print']);
/// ```
pub(super) fn parse_write_boot_units(
    words: &[&str]
) -> Result<WriteBootUnitsRequest, ArgumentRefusal> {
    let mut checkout: Option<PathBuf> = None;
    let mut print: bool = false;
    let mut replace: bool = false;
    let mut index: usize = 0;
    while index < words.len() {
        match words[index] {
            PRINT_OPTION => {
                if print {
                    return Err(ArgumentRefusal::RepeatedOption {
                        option: PRINT_OPTION,
                    });
                }
                print = true;
                index += 1;
            }
            REPLACE_OPTION => {
                if replace {
                    return Err(ArgumentRefusal::RepeatedOption {
                        option: REPLACE_OPTION,
                    });
                }
                replace = true;
                index += 1;
            }
            CHECKOUT_OPTION => {
                let Some(value) = words.get(index + 1).copied() else {
                    return Err(ArgumentRefusal::MissingValue {
                        option: CHECKOUT_OPTION,
                    });
                };
                if checkout.is_some() {
                    return Err(ArgumentRefusal::RepeatedOption {
                        option: CHECKOUT_OPTION,
                    });
                }
                checkout = Some(PathBuf::from(value));
                index += 2;
            }
            other => {
                return Err(ArgumentRefusal::UnexpectedArgument {
                    word: other.to_string(),
                });
            }
        }
    }
    let Some(given_checkout) = checkout else {
        return Err(ArgumentRefusal::MissingOption {
            option: CHECKOUT_OPTION,
        });
    };
    return Ok(WriteBootUnitsRequest {
        checkout: given_checkout,
        print,
        replace,
    });
}

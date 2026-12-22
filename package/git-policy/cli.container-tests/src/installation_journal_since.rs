//! What:
//!  Formatting one moment for `journalctl --since` in UTC with second precision.
//! Why:
//!  An install reads the sample commit's service journal from two seconds before it started,
//!  and the captured TypeScript writes the moment as `YYYY-MM-DD HH:MM:SS UTC`
//!  without a time-zone conversion to the host's local zone.
//!  Captured from `journalSince` in `package/git-policy/cli/bin/native-install-steps.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export function journalSince({ moment }: { moment: Date }): string
//! ```

/// Import the shared refusal type for moments outside the captured calendar range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // toISOString throws RangeError for an invalid Date.
/// ```
use crate::installation_gate_error::InstallationGateError;

/// What:
///  `MILLISECONDS_PER_SECOND` converts the input milliseconds to whole seconds.
/// Why:
///  The captured format drops fractional milliseconds by taking the UTC date-time slice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLISECONDS_PER_SECOND = 1_000;
/// ```
const MILLISECONDS_PER_SECOND: i64 = 1_000;

/// What:
///  `SECONDS_PER_DAY` splits whole seconds into days and the time of day.
/// Why:
///  The calendar conversion works in whole days since the Unix epoch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECONDS_PER_DAY = 86_400;
/// ```
const SECONDS_PER_DAY: i64 = 86_400;

/// What:
///  `MINUTES_PER_HOUR` and `SECONDS_PER_MINUTE` convert the split time to minutes and seconds.
/// Why:
///  The captured line prints minute and second fields with two digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINUTES_PER_HOUR = 60;
/// const SECONDS_PER_MINUTE = 60;
/// ```
const MINUTES_PER_HOUR: i64 = 60;

/// What:
///  `SECONDS_PER_MINUTE` is the divisor turning remaining seconds into a minute field.
/// Why:
///  The captured line prints seconds modulo a minute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECONDS_PER_MINUTE = 60;
/// ```
const SECONDS_PER_MINUTE: i64 = 60;

/// What:
///  `MINIMUM_YEAR` and `MAXIMUM_YEAR` bound the four-digit year the captured format prints.
/// Why:
///  JavaScript `toISOString` changes width outside this range,
///  while the captured slice keeps 19 characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINIMUM_YEAR = 0;
/// const MAXIMUM_YEAR = 9_999;
/// ```
const MINIMUM_YEAR: i64 = 0;

/// What:
///  `MAXIMUM_YEAR` is the last four-digit year `toISOString` prints without a sign.
/// Why:
///  The captured `slice(0, 19)` assumes this four-digit layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAXIMUM_YEAR = 9_999;
/// ```
const MAXIMUM_YEAR: i64 = 9_999;

/// What:
///  `civil_date_from_days_since_epoch` converts a day count since 1970-01-01 into year,
///  month and day.
/// Why:
///  The captured UTC formatting needs the Gregorian calendar date of any day in the supported range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function civilDateFromDaysSinceEpoch(days: number): [number, number, number]
/// ```
fn civil_date_from_days_since_epoch(days_since_epoch: i64) -> (i64, i64, i64) {
    // What:
    //  `z` shifts the epoch to 0000-03-01, the start of a 400-year cycle.
    // Why:
    //  This places the leap day at the end of the year for simple arithmetic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const z = days + 719468;
    // ```
    let z: i64 = days_since_epoch + 719_468;
    // What:
    //  `era` is the 400-year cycle index, rounded down for negative days.
    // Why:
    //  Rust `/` truncates toward zero, so negative values subtract the cycle span first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const era = Math.trunc((z >= 0 ? z : z - 146096) / 146097);
    // ```
    let era: i64 = if z >= 0 {
        z / 146_097
    } else {
        (z - 146_096) / 146_097
    };
    // What:
    //  `day_of_era` is the zero-based day within the current 400-year cycle.
    // Why:
    //  Later steps read the year and day of year inside one cycle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const doe = z - era * 146097;
    // ```
    let day_of_era: i64 = z - era * 146_097;
    // What:
    //  `year_of_era` estimates the year within the cycle, 0 through 399.
    // Why:
    //  The estimate is exact after accounting for leap years.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const yoe = (doe - Math.floor(doe / 1460) + Math.floor(doe / 36524) - Math.floor(doe / 146096)) / 365;
    // ```
    let year_of_era: i64 =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    // What:
    //  `year` is the full Gregorian year before the March-based adjustment.
    // Why:
    //  The shifted calendar year needs one correction for January and February.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let year = yoe + era * 400;
    // ```
    let mut year: i64 = year_of_era + era * 400;
    // What:
    //  `day_of_year` is the zero-based day within this March-based year.
    // Why:
    //  It converts into a month and day below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const doy = doe - (365 * yoe + Math.floor(yoe / 4) - Math.floor(yoe / 100));
    // ```
    let day_of_year: i64 =
        day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    // What:
    //  `month_index` is the zero-based month in the shifted calendar.
    // Why:
    //  A 153-day repeating month pattern maps the day to a month.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mp = Math.floor((5 * doy + 2) / 153);
    // ```
    let month_index: i64 = (5 * day_of_year + 2) / 153;
    // What:
    //  `day` is the day of month, 1 through 31.
    // Why:
    //  The captured format prints two digits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const day = doy - Math.floor((153 * mp + 2) / 5) + 1;
    // ```
    let day: i64 = day_of_year - (153 * month_index + 2) / 5 + 1;
    // What:
    //  `month` maps March-based month index to the ordinary calendar month.
    // Why:
    //  March is index zero and becomes month 3.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const month = mp < 10 ? mp + 3 : mp - 9;
    // ```
    let month: i64 = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    // What:
    //  Years with January or February are incremented in the ordinary calendar.
    // Why:
    //  The shifted calendar places those months at the end of the previous year.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (month <= 2) year += 1;
    // ```
    if month <= 2 {
        year += 1;
    }
    // What:
    //  The tuple returns year, month and day in ordinary Gregorian order.
    // Why:
    //  The formatter prints them in that order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [year, month, day];
    // ```
    return (year, month, day);
}

/// What:
///  `journal_since` formats a Unix millisecond moment as `journalctl --since` reads it in UTC.
/// Why:
///  The install reads the sample commit's service journal from this timestamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function journalSince({ moment }: { moment: Date }): string
/// ```
pub fn journal_since(unix_milliseconds: i64) -> Result<String, InstallationGateError> {
    // What:
    //  `whole_seconds` floors the milliseconds toward negative infinity,
    //  matching the second shown by `toISOString` for pre-epoch moments.
    // Why:
    //  `-1` ms is 23:59:59 on the previous day, not 00:00:00 of the epoch day.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wholeSeconds = Math.floor(unixMilliseconds / 1000);
    // ```
    let whole_seconds: i64 = unix_milliseconds.div_euclid(MILLISECONDS_PER_SECOND);
    // What:
    //  `days_since_epoch` is the whole day count, floored for negative times.
    // Why:
    //  The calendar conversion takes a day number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const days = Math.floor(wholeSeconds / 86400);
    // ```
    let days_since_epoch: i64 = whole_seconds.div_euclid(SECONDS_PER_DAY);
    // What:
    //  `seconds_of_day` is the nonnegative second within this day.
    // Why:
    //  The formatter splits it into hour, minute and second fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondsOfDay = ((wholeSeconds % 86400) + 86400) % 86400;
    // ```
    let seconds_of_day: i64 = whole_seconds.rem_euclid(SECONDS_PER_DAY);
    // What:
    //  `date` is the Gregorian year, month and day for this day number.
    // Why:
    //  The captured output prints the UTC calendar date.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [year, month, day] = civilDateFromDaysSinceEpoch(days);
    // ```
    let (year, month, day): (i64, i64, i64) = civil_date_from_days_since_epoch(days_since_epoch);
    // What:
    //  A year outside the captured four-digit range is refused.
    // Why:
    //  JavaScript's ISO format changes width outside it and the captured slice assumes this layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // The captured install only supplies current dates in [0, 9999].
    // ```
    if !(MINIMUM_YEAR..=MAXIMUM_YEAR).contains(&year) {
        // What:
        //  `Err(...)` wraps the refusal sentence in the error variant.
        // Why:
        //  The caller can report an unformattable moment instead of printing a wrong date.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeGateError('the moment is outside the captured UTC journal format');
        // ```
        return Err(InstallationGateError::new(String::from(
            "the moment is outside the captured UTC journal format",
        )));
    }
    // What:
    //  `hour` is the hour field, zero through twenty-three.
    // Why:
    //  The captured format prints two hour digits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hour = Math.floor(secondsOfDay / 3600);
    // ```
    let hour: i64 = seconds_of_day / (MINUTES_PER_HOUR * SECONDS_PER_MINUTE);
    // What:
    //  `remaining_after_hours` is the second count left after whole hours.
    // Why:
    //  Minutes and seconds come from the remaining seconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remainingAfterHours = secondsOfDay - hour * 3600;
    // ```
    let remaining_after_hours: i64 =
        seconds_of_day - hour * MINUTES_PER_HOUR * SECONDS_PER_MINUTE;
    // What:
    //  `minute` is the minute field, zero through fifty-nine.
    // Why:
    //  The captured format prints two minute digits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const minute = Math.floor(remainingAfterHours / 60);
    // ```
    let minute: i64 = remaining_after_hours / SECONDS_PER_MINUTE;
    // What:
    //  `second` is the second field, zero through fifty-nine.
    // Why:
    //  The captured format prints two second digits and no fraction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = remainingAfterHours % 60;
    // ```
    let second: i64 = remaining_after_hours % SECONDS_PER_MINUTE;
    // What:
    //  `format!` writes the captured `YYYY-MM-DD HH:MM:SS UTC` spelling with zero-padded fields.
    // Why:
    //  `journalctl --since` reads this exact UTC form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${year}-${month}-${day} ${hour}:${minute}:${second} UTC`;
    // ```
    return Ok(format!(
        "{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02} UTC"
    ));
}

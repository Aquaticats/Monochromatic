//! What:
//!  The current time as the ISO 8601 text the reference report writes.
//! Why:
//!  the report's `date` field uses `new Date().toISOString()` with millisecond precision and `Z`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! new Date().toISOString()
//! ```

/// What:
///  `SystemTime` and `UNIX_EPOCH` read the wall clock as a duration since 1970.
/// Why:
///  the report date is an absolute UTC timestamp with milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now()
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// What:
///  Convert a count of days since 1970-01-01 into a civil year,
///  month and day.
/// Why:
///  the standard library has no calendar formatting and the report needs UTC date fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const date = new Date(milliseconds); date.getUTCFullYear(); date.getUTCMonth(); date.getUTCDate();
/// ```
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    // What: Shift the epoch to 0000-03-01 so leap day is the last day of the cycle.
    // Why:  the era arithmetic then handles leap years without a branch per year.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const z = days + 719468;
    // ```
    let shifted: i64 = days + 719_468;
    // What: Divide into 400-year eras with floor division for dates before 1970.
    // Why:
    //  the reference can format dates before the Unix epoch as well as after.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const era = Math.floor(z / 146097);
    // ```
    let era: i64 = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    // What: Read the day of the era.
    // Why:  the remaining day count decides the year, month and day.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const doe = z - era * 146097;
    // ```
    let day_of_era: i64 = shifted - era * 146_097;
    // What: Compute the year of the era from the 365-day and leap corrections.
    // Why:  every four years is a leap year except every hundred except every four hundred.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const yoe = Math.floor((doe - Math.floor(doe / 1460) + Math.floor(doe / 36524) - Math.floor(doe / 146096)) / 365);
    // ```
    let year_of_era: i64 = (day_of_era
        - day_of_era / 1_460
        + day_of_era / 36_524
        - day_of_era / 146_096)
        / 365;
    // What: Add the era years to obtain the civil year.
    // Why:
    //  the 400-year cycle counts from year zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let year = yoe + era * 400;
    // ```
    let mut year: i64 = year_of_era + era * 400;
    // What: Compute the zero-based day of the year.
    // Why:  the month and day come from that day count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const doy = doe - (365 * yoe + Math.floor(yoe / 4) - Math.floor(yoe / 100));
    // ```
    let day_of_year: i64 =
        day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    // What: Compute the shifted month index, where March is zero.
    // Why:  a 153-day five-month cycle maps each month to a fixed length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mp = Math.floor((5 * doy + 2) / 153);
    // ```
    let month_shifted: i64 = (5 * day_of_year + 2) / 153;
    // What: Compute the day of the month.
    // Why:
    //  the report prints the calendar day.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const day = doy - Math.floor((153 * mp + 2) / 5) + 1;
    // ```
    let day: i64 = day_of_year - (153 * month_shifted + 2) / 5 + 1;
    // What: Convert the shifted month back to a one-based calendar month.
    // Why:  January and February are the last two months of the shifted year.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const month = mp < 10 ? mp + 3 : mp - 9;
    // ```
    let month: i64 = if month_shifted < 10 {
        month_shifted + 3
    } else {
        month_shifted - 9
    };
    if month <= 2 {
        // What: Add one year for January and February.
        // Why:  those months belong to the next civil year after the shifted March cycle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (month <= 2) year += 1;
        // ```
        year += 1;
    }
    return (year, month as u32, day as u32);
}

/// What:
///  Return the current UTC timestamp in ISO 8601 form with milliseconds.
/// Why:
///  the report document's date field matches `new Date().toISOString()`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Date().toISOString()
/// ```
pub fn iso_timestamp_now() -> String {
    // What: Read wall-clock duration since the Unix epoch.
    // Why:  seconds and milliseconds split into date and time text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = new Date();
    // ```
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    // What: `total_seconds` is the signed whole-second count.
    // Why:  floor division yields the UTC day count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = Math.floor(now.getTime() / 1000);
    // ```
    let total_seconds: i64 = duration.as_secs() as i64;
    // What: Split the timestamp into UTC days and seconds within the day.
    // Why:  the date and time fields derive from those two values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const days = Math.floor(seconds / 86400); const secondOfDay = ((seconds % 86400) + 86400) % 86400;
    // ```
    let days: i64 = total_seconds.div_euclid(86_400);
    let second_of_day: i64 = total_seconds.rem_euclid(86_400);
    // What: Compute year, month and day of the UTC date.
    // Why:  the report prints calendar fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [year, month, day] = civilFromDays(days);
    // ```
    let (year, month, day) = civil_from_days(days);
    // What: Split the seconds of the day into hours, minutes and seconds.
    // Why:  each time field has its own two-digit position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hour = Math.floor(secondOfDay / 3600); const minute = Math.floor(secondOfDay / 60) % 60; const second = secondOfDay % 60;
    // ```
    let hour: i64 = second_of_day / 3_600;
    let minute: i64 = (second_of_day / 60) % 60;
    let second: i64 = second_of_day % 60;
    // What: Read the millisecond part of the clock duration.
    // Why:  `toISOString` always prints three fractional digits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const milliseconds = now.getUTCMilliseconds();
    // ```
    let milliseconds: u32 = duration.subsec_millis();
    // What: Format all fields in the reference timestamp pattern.
    // Why:  the document's date text matches the captured format.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${year}-${month}-${day}T${hour}:${minute}:${second}.${milliseconds}Z`;
    // ```
    return format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{milliseconds:03}Z"
    );
}

/// # Date and Time Kata
///
/// Implement date and time functions from first principles: leap years,
/// month lengths, day-of-year, date differences, day-of-week, and formatting.
///
/// ## Functions to implement:
/// - `is_leap_year(year: i32) -> bool`
/// - `days_in_month(year: i32, month: u32) -> u32`
/// - `days_in_year(year: i32) -> u32`
/// - `day_of_year(year: i32, month: u32, day: u32) -> u32`
/// - `days_between(y1: i32, m1: u32, d1: u32, y2: i32, m2: u32, d2: u32) -> i64`
/// - `day_of_week(year: i32, month: u32, day: u32) -> &'static str`
/// - `format_date(year: i32, month: u32, day: u32) -> String`
///
/// ## Hints:
/// - is_leap_year: divisible by 4, not by 100, unless also by 400
/// - days_in_month: match on month, February depends on leap year
/// - day_of_year: sum days_in_month for months before the given month, add day
/// - days_between: convert both dates to a day count from a reference, subtract
/// - day_of_week: use Tomohiko Sakamoto's algorithm
/// - format_date: use format!() with zero-padded fields
///
/// ## Tests: 10

use kata_harness::run_tests;

/// Returns true if `year` is a leap year under the Gregorian calendar.
fn is_leap_year(_year: i32) -> bool {
    // TODO: divisible by 4, not by 100, unless also by 400
    todo!()
}

/// Returns the number of days in the given month (1-12) of the given year.
fn days_in_month(_year: i32, _month: u32) -> u32 {
    // TODO: match on month, February is 28 or 29 depending on leap year
    todo!()
}

/// Returns the number of days in the given year (365 or 366).
fn days_in_year(_year: i32) -> u32 {
    // TODO: 366 if leap year, 365 otherwise
    todo!()
}

/// Returns the ordinal day of the year (Jan 1 = 1, Dec 31 = 365 or 366).
fn day_of_year(_year: i32, _month: u32, _day: u32) -> u32 {
    // TODO: sum days_in_month for all months before `month`, then add `day`
    todo!()
}

/// Returns the signed number of days from date1 to date2.
/// Positive if date2 is after date1, negative if before.
fn days_between(
    _y1: i32, _m1: u32, _d1: u32,
    _y2: i32, _m2: u32, _d2: u32,
) -> i64 {
    // TODO: convert each date to an absolute day number, subtract
    // One approach: count days from year 0 to each date
    todo!()
}

/// Returns the name of the day of the week for the given date.
/// Uses Tomohiko Sakamoto's algorithm.
fn day_of_week(_year: i32, _month: u32, _day: u32) -> &'static str {
    // TODO: Sakamoto's algorithm:
    //   t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4]
    //   if month < 3 { year -= 1 }
    //   (year + year/4 - year/100 + year/400 + t[month-1] + day) % 7
    //   0=Sunday, 1=Monday, ..., 6=Saturday
    todo!()
}

/// Formats a date as "YYYY-MM-DD" (ISO 8601).
fn format_date(_year: i32, _month: u32, _day: u32) -> String {
    // TODO: use format!() with zero-padded fields: {:04}-{:02}-{:02}
    todo!()
}

// --- Tests ---

run_tests! {
    "Date and Time",

    "is_leap_year: common leap years" => {
        assert!(is_leap_year(2024));
        assert!(is_leap_year(2000));
        assert!(is_leap_year(1600));
    },

    "is_leap_year: non-leap years" => {
        assert!(!is_leap_year(2023));
        assert!(!is_leap_year(1900));
        assert!(!is_leap_year(2100));
    },

    "days_in_month: regular months" => {
        assert_eq!(days_in_month(2023, 1), 31);
        assert_eq!(days_in_month(2023, 4), 30);
        assert_eq!(days_in_month(2023, 7), 31);
        assert_eq!(days_in_month(2023, 12), 31);
    },

    "days_in_month: February leap and non-leap" => {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2023, 2), 28);
    },

    "days_in_year: leap and non-leap" => {
        assert_eq!(days_in_year(2024), 366);
        assert_eq!(days_in_year(2023), 365);
        assert_eq!(days_in_year(1900), 365);
        assert_eq!(days_in_year(2000), 366);
    },

    "day_of_year: first and last days" => {
        assert_eq!(day_of_year(2023, 1, 1), 1);
        assert_eq!(day_of_year(2023, 12, 31), 365);
        assert_eq!(day_of_year(2024, 12, 31), 366);
    },

    "day_of_year: mid-year dates" => {
        assert_eq!(day_of_year(2023, 3, 1), 60);   // 31 (Jan) + 28 (Feb) + 1
        assert_eq!(day_of_year(2024, 3, 1), 61);   // 31 (Jan) + 29 (Feb) + 1
    },

    "days_between: same date and adjacent dates" => {
        assert_eq!(days_between(2023, 1, 1, 2023, 1, 1), 0);
        assert_eq!(days_between(2023, 1, 1, 2023, 1, 2), 1);
        assert_eq!(days_between(2023, 1, 2, 2023, 1, 1), -1);
    },

    "days_between: across years" => {
        assert_eq!(days_between(2023, 1, 1, 2024, 1, 1), 365);
        assert_eq!(days_between(2024, 1, 1, 2025, 1, 1), 366);
    },

    "day_of_week: known dates" => {
        assert_eq!(day_of_week(2024, 1, 1), "Monday");
        assert_eq!(day_of_week(2023, 12, 25), "Monday");
        assert_eq!(day_of_week(1970, 1, 1), "Thursday");
        assert_eq!(day_of_week(2000, 2, 29), "Tuesday");
    },

    "format_date: ISO 8601" => {
        assert_eq!(format_date(2024, 1, 5), "2024-01-05");
        assert_eq!(format_date(2023, 12, 25), "2023-12-25");
        assert_eq!(format_date(800, 3, 14), "0800-03-14");
    },
}

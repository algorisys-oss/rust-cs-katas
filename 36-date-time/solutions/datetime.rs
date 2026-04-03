/// # Date and Time Kata -- Solution
///
/// Date and time functions implemented from first principles.

use kata_harness::run_tests;

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 => 31,
        2 => if is_leap_year(year) { 29 } else { 28 },
        3 => 31,
        4 => 30,
        5 => 31,
        6 => 30,
        7 => 31,
        8 => 31,
        9 => 30,
        10 => 31,
        11 => 30,
        12 => 31,
        _ => panic!("invalid month: {}", month),
    }
}

fn days_in_year(year: i32) -> u32 {
    if is_leap_year(year) { 366 } else { 365 }
}

fn day_of_year(year: i32, month: u32, day: u32) -> u32 {
    let mut result = 0;
    for m in 1..month {
        result += days_in_month(year, m);
    }
    result + day
}

/// Convert a date to an absolute day number (days since a reference point).
/// Uses complete years before `year` for the leap-day count.
fn date_to_days(year: i32, month: u32, day: u32) -> i64 {
    let y = (year - 1) as i64;
    // Days from complete years (years 1 through year-1)
    let mut total = (year as i64 - 1) * 365 + y / 4 - y / 100 + y / 400;
    // Add days for complete months in this year
    for m in 1..month {
        total += days_in_month(year, m) as i64;
    }
    total + day as i64
}

fn days_between(
    y1: i32, m1: u32, d1: u32,
    y2: i32, m2: u32, d2: u32,
) -> i64 {
    date_to_days(y2, m2, d2) - date_to_days(y1, m1, d1)
}

fn day_of_week(year: i32, month: u32, day: u32) -> &'static str {
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut y = year;
    if month < 3 {
        y -= 1;
    }
    let y = y as i64;
    let idx = ((y + y / 4 - y / 100 + y / 400 + t[(month - 1) as usize] as i64 + day as i64) % 7) as usize;
    ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"][idx]
}

fn format_date(year: i32, month: u32, day: u32) -> String {
    format!("{:04}-{:02}-{:02}", year, month, day)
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
        assert_eq!(day_of_year(2023, 3, 1), 60);
        assert_eq!(day_of_year(2024, 3, 1), 61);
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

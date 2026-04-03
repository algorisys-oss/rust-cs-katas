# Module 36: Date and Time

## Time From First Principles

Computers need a way to represent "when" something happens. The universal
solution: pick a fixed moment in history and count seconds from there.

### The Unix Epoch

The Unix epoch is **1970-01-01 00:00:00 UTC**. Every timestamp on a Unix system
is the number of seconds since that moment.

```
Epoch:  1970-01-01 00:00:00 UTC  =  0
        1970-01-01 00:00:01 UTC  =  1
        1970-01-01 00:01:00 UTC  =  60
        1970-01-02 00:00:00 UTC  =  86400  (60 * 60 * 24)
        2024-01-01 00:00:00 UTC  =  1704067200
```

This is elegant: a single integer represents any point in time. But to display
it as "January 1, 2024", we need to convert between seconds and
year/month/day/hour/minute/second -- and that requires understanding calendars.

### The Gregorian Calendar

Our calendar has irregular month lengths and leap years:

```
Month lengths:
  Jan=31  Feb=28/29  Mar=31  Apr=30  May=31  Jun=30
  Jul=31  Aug=31     Sep=30  Oct=31  Nov=30  Dec=31
```

### Leap Years

A year is a leap year if:
1. It is divisible by 4, **AND**
2. It is NOT divisible by 100, **UNLESS**
3. It is also divisible by 400.

```
  2000 -> leap (divisible by 400)
  1900 -> NOT leap (divisible by 100, not 400)
  2024 -> leap (divisible by 4, not 100)
  2023 -> NOT leap (not divisible by 4)
```

This gives us 365 days in a normal year, 366 in a leap year.

### Day of the Week

Given a date, how do you find the weekday? Several algorithms exist:

**Tomohiko Sakamoto's algorithm** is compact and elegant:
```
t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4]
if month < 3: year -= 1
day_of_week = (year + year/4 - year/100 + year/400 + t[month-1] + day) % 7
```
Result: 0 = Sunday, 1 = Monday, ..., 6 = Saturday

### Timezones

UTC is the universal reference. Local times are UTC plus or minus an offset:

```
UTC-5:00  (Eastern US)     UTC+5:30  (India)
UTC+0:00  (London/GMT)     UTC+9:00  (Japan)
UTC+1:00  (Central Europe) UTC+13:00 (Tonga)
```

Daylight saving time makes this even more complex -- offsets change seasonally.

### Formatting

The ISO 8601 standard defines a universal format: `YYYY-MM-DD` for dates and
`YYYY-MM-DDThh:mm:ssZ` for full timestamps. This format sorts lexicographically,
which is extremely useful.

## Rust's std::time

Rust provides three types in `std::time`:

- **`Duration`** -- a span of time (seconds + nanoseconds)
- **`Instant`** -- a monotonic clock for measuring elapsed time (no wall clock)
- **`SystemTime`** -- wall clock time, can go backwards (NTP adjustments)

```rust
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

let start = Instant::now();
// ... do work ...
let elapsed: Duration = start.elapsed();

let now = SystemTime::now();
let since_epoch = now.duration_since(UNIX_EPOCH).unwrap();
```

`std::time` intentionally does NOT provide calendar operations (year, month,
day, formatting). For real-world date/time work, use the **chrono** crate,
which handles timezones, formatting, parsing, and calendar arithmetic correctly.

## Exercises

In `exercises/datetime.rs`, implement date/time functions from first principles:

- `is_leap_year` -- the leap year rule
- `days_in_month` -- accounting for leap February
- `days_in_year` -- 365 or 366
- `day_of_year` -- ordinal day (Jan 1 = 1, Dec 31 = 365 or 366)
- `days_between` -- signed difference between two dates
- `day_of_week` -- weekday name from a date
- `format_date` -- ISO 8601 date string

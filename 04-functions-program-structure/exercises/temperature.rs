/// # Temperature Conversion Kata
///
/// Practice writing basic functions with explicit types and expression-based returns.
///
/// ## Functions to implement:
/// - `celsius_to_fahrenheit(c: f64) -> f64`
/// - `fahrenheit_to_celsius(f: f64) -> f64`
/// - `celsius_to_kelvin(c: f64) -> f64`
/// - `temperature_category(celsius: f64) -> &'static str`
///
/// ## Formulas:
/// - F = C * 9/5 + 32
/// - C = (F - 32) * 5/9
/// - K = C + 273.15
///
/// ## Categories (in Celsius):
/// - "freezing"     : <= 0
/// - "cold"         : > 0 and <= 15
/// - "comfortable"  : > 15 and <= 30
/// - "hot"          : > 30 and <= 45
/// - "extreme"      : > 45
///
/// ## Tests: 10

use kata_harness::run_tests;

// --- Implement these functions ---

/// Convert Celsius to Fahrenheit.
fn celsius_to_fahrenheit(_c: f64) -> f64 {
    // TODO: implement using the formula F = C * 9/5 + 32
    todo!()
}

/// Convert Fahrenheit to Celsius.
fn fahrenheit_to_celsius(_f: f64) -> f64 {
    // TODO: implement using the formula C = (F - 32) * 5/9
    todo!()
}

/// Convert Celsius to Kelvin.
fn celsius_to_kelvin(_c: f64) -> f64 {
    // TODO: implement using the formula K = C + 273.15
    todo!()
}

/// Categorize a temperature given in Celsius.
/// Returns one of: "freezing", "cold", "comfortable", "hot", "extreme"
fn temperature_category(_celsius: f64) -> &'static str {
    // TODO: use if/else or match to categorize the temperature
    todo!()
}

// --- Tests ---

run_tests! {
    "Temperature Conversions",

    "0C -> 32F" => {
        assert!((celsius_to_fahrenheit(0.0) - 32.0).abs() < 1e-9);
    },

    "100C -> 212F" => {
        assert!((celsius_to_fahrenheit(100.0) - 212.0).abs() < 1e-9);
    },

    "-40C -> -40F (crossover point)" => {
        assert!((celsius_to_fahrenheit(-40.0) - (-40.0)).abs() < 1e-9);
    },

    "32F -> 0C" => {
        assert!((fahrenheit_to_celsius(32.0) - 0.0).abs() < 1e-9);
    },

    "212F -> 100C" => {
        assert!((fahrenheit_to_celsius(212.0) - 100.0).abs() < 1e-9);
    },

    "0C -> 273.15K" => {
        assert!((celsius_to_kelvin(0.0) - 273.15).abs() < 1e-9);
    },

    "-273.15C -> 0K (absolute zero)" => {
        assert!((celsius_to_kelvin(-273.15) - 0.0).abs() < 1e-9);
    },

    "category: -10C is freezing" => {
        assert_eq!(temperature_category(-10.0), "freezing");
    },

    "category: 20C is comfortable" => {
        assert_eq!(temperature_category(20.0), "comfortable");
    },

    "category: 50C is extreme" => {
        assert_eq!(temperature_category(50.0), "extreme");
    },
}

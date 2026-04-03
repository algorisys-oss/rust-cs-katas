/// # Temperature Conversion Kata -- Solution
///
/// Demonstrates basic functions with expression-based returns.

use kata_harness::run_tests;

/// Convert Celsius to Fahrenheit.
fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

/// Convert Fahrenheit to Celsius.
fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

/// Convert Celsius to Kelvin.
fn celsius_to_kelvin(c: f64) -> f64 {
    c + 273.15
}

/// Categorize a temperature given in Celsius.
fn temperature_category(celsius: f64) -> &'static str {
    if celsius <= 0.0 {
        "freezing"
    } else if celsius <= 15.0 {
        "cold"
    } else if celsius <= 30.0 {
        "comfortable"
    } else if celsius <= 45.0 {
        "hot"
    } else {
        "extreme"
    }
}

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

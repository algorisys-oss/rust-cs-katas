/// # Conditional Compilation Kata
///
/// Practice cfg attributes, cfg! macro, and conditional compilation patterns.
///
/// ## Functions to implement:
/// - `fn platform_name() -> &'static str` -- returns OS name using cfg
/// - `fn pointer_width() -> usize` -- returns 32 or 64 based on target
/// - `fn debug_or_release() -> &'static str` -- "debug" in debug, "release" in release
/// - `fn greeting(name: &str) -> String` -- uses cfg to choose formal/informal
/// - `fn is_test_mode() -> bool` -- true when running tests
///
/// ## Hints:
/// - cfg!(target_os = "linux") returns true/false at runtime
/// - #[cfg(target_pointer_width = "64")] compiles conditionally
/// - #[cfg(debug_assertions)] is true in debug builds
/// - #[cfg(test)] is true when running cargo test
/// - You can combine: #[cfg(all(...))] #[cfg(any(...))] #[cfg(not(...))]
///
/// ## Tests: 6

use kata_harness::run_tests;

/// Return the name of the current operating system.
/// Uses runtime cfg! checks so all branches compile.
fn platform_name() -> &'static str {
    // TODO: use cfg! macro to check target_os
    // Return "linux", "macos", "windows", or "unknown"
    todo!()
}

/// Return the pointer width of the current platform (32 or 64).
fn pointer_width() -> usize {
    // TODO: use cfg! to check target_pointer_width
    todo!()
}

/// Return "debug" in debug builds, "release" in release builds.
fn debug_or_release() -> &'static str {
    // TODO: use cfg!(debug_assertions) to determine build mode
    todo!()
}

/// Generate a greeting. In test mode, use informal "Hey"; otherwise use "Hello".
fn greeting(_name: &str) -> String {
    // TODO: use a cfg-based helper to choose the prefix
    // Since we always run in the test harness, the "test" path will be taken
    // when running via cargo run --bin as well (cfg(test) is NOT set for bins).
    // So instead, use debug_assertions as a proxy for "development" mode.
    todo!()
}

/// Return true when debug_assertions are enabled (debug builds).
/// This demonstrates runtime cfg checking.
fn is_debug_build() -> bool {
    // TODO: cfg!(debug_assertions)
    todo!()
}

/// Demonstrate compile-time conditional function selection.
/// This function always exists but returns different values based on platform.
fn architecture_info() -> &'static str {
    // TODO: use cfg! to check target_arch
    // Return "x86_64", "aarch64", or "other"
    todo!()
}

// --- Tests ---

run_tests! {
    "Conditional Compilation",

    "platform_name returns valid os" => {
        let name = platform_name();
        assert!(
            ["linux", "macos", "windows", "unknown"].contains(&name),
            "got: {}", name
        );
    },

    "pointer_width is 32 or 64" => {
        let width = pointer_width();
        assert!(width == 32 || width == 64, "got: {}", width);
    },

    "debug_or_release in debug" => {
        // When running cargo run (debug), this should be "debug"
        let mode = debug_or_release();
        assert!(mode == "debug" || mode == "release");
    },

    "greeting includes name" => {
        let g = greeting("Alice");
        assert!(g.contains("Alice"), "got: {}", g);
    },

    "is_debug_build returns bool" => {
        // Just verify it returns without panicking and gives a valid result
        let result = is_debug_build();
        // In debug mode (cargo run), this should be true
        // In release mode, it would be false
        assert_eq!(result, cfg!(debug_assertions));
    },

    "architecture_info returns valid arch" => {
        let arch = architecture_info();
        assert!(
            ["x86_64", "aarch64", "other"].contains(&arch),
            "got: {}", arch
        );
    },
}

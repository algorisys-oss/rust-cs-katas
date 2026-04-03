/// # Conditional Compilation Kata -- Solution
///
/// cfg attributes and conditional compilation patterns.

use kata_harness::run_tests;

fn platform_name() -> &'static str {
    if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "unknown"
    }
}

fn pointer_width() -> usize {
    if cfg!(target_pointer_width = "64") {
        64
    } else {
        32
    }
}

fn debug_or_release() -> &'static str {
    if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    }
}

fn greeting(name: &str) -> String {
    if cfg!(debug_assertions) {
        format!("Hey, {}!", name)
    } else {
        format!("Hello, {}.", name)
    }
}

fn is_debug_build() -> bool {
    cfg!(debug_assertions)
}

fn architecture_info() -> &'static str {
    if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "other"
    }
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
        let mode = debug_or_release();
        assert!(mode == "debug" || mode == "release");
    },

    "greeting includes name" => {
        let g = greeting("Alice");
        assert!(g.contains("Alice"), "got: {}", g);
    },

    "is_debug_build returns bool" => {
        let result = is_debug_build();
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

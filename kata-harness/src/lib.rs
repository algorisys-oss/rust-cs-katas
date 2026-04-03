/// Macro for creating a visual test harness that matches the C-katas style.
///
/// Usage:
/// ```rust
/// use kata_harness::run_tests;
///
/// run_tests! {
///     "Kata Title",
///     "test description" => { assert_eq!(1 + 1, 2); },
///     "another test"     => { assert!(true); },
/// }
/// ```
///
/// This generates a `main()` function that runs each test, catches panics
/// (including `todo!()`), and prints pass/fail results:
///
/// ```text
/// === Kata Title ===
///
///   Test 1: test description                       [PASS]
///   Test 2: another test                           [PASS]
///
/// === Results: 2 / 2 passed ===
/// ```
#[macro_export]
macro_rules! run_tests {
    ($title:expr, $( $test_name:expr => $body:block ),+ $(,)?) => {
        fn main() {
            let mut passed = 0u32;
            let mut total = 0u32;

            println!("=== {} ===\n", $title);

            $(
                total += 1;
                print!("  Test {}: {:<40} ", total, $test_name);
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| $body)) {
                    Ok(_) => {
                        println!("[PASS]");
                        passed += 1;
                    }
                    Err(_) => {
                        println!("[FAIL]");
                    }
                }
            )+

            println!("\n=== Results: {} / {} passed ===", passed, total);
            ::std::process::exit(if passed == total { 0 } else { 1 });
        }
    };
}

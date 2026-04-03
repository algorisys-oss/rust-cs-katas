/// # Tower of Hanoi Kata
///
/// The Tower of Hanoi is a classic recursive puzzle. You have three pegs and n
/// disks of different sizes stacked on the first peg (largest on bottom). Move
/// all disks to the target peg, one at a time, never placing a larger disk on
/// a smaller one.
///
/// ## Functions to implement:
/// - `fn hanoi(n: u32, from: char, to: char, aux: char) -> Vec<String>`
///
/// ## Algorithm:
/// 1. Move n-1 disks from `from` to `aux` (using `to` as auxiliary)
/// 2. Move disk n from `from` to `to`
/// 3. Move n-1 disks from `aux` to `to` (using `from` as auxiliary)
///
/// ## Hints:
/// - Base case: n == 0 -> return empty vec
/// - Each move is a String like "A -> C"
/// - Collect moves from step 1, add the big move, collect moves from step 3
///
/// ## Tests: 6

use kata_harness::run_tests;

/// Solve the Tower of Hanoi for n disks.
/// Returns a list of moves like ["A -> C", "A -> B", "C -> B", ...].
fn hanoi(_n: u32, _from: char, _to: char, _aux: char) -> Vec<String> {
    // TODO: base case for n == 0
    // TODO: recursively move n-1 disks from `from` to `aux`
    // TODO: move disk n from `from` to `to`
    // TODO: recursively move n-1 disks from `aux` to `to`
    todo!()
}

run_tests! {
    "Tower of Hanoi",

    "0 disks = no moves" => {
        let moves = hanoi(0, 'A', 'C', 'B');
        assert!(moves.is_empty());
    },

    "1 disk = one move" => {
        let moves = hanoi(1, 'A', 'C', 'B');
        assert_eq!(moves, vec!["A -> C"]);
    },

    "2 disks = 3 moves" => {
        let moves = hanoi(2, 'A', 'C', 'B');
        assert_eq!(moves.len(), 3);
        assert_eq!(moves, vec!["A -> B", "A -> C", "B -> C"]);
    },

    "3 disks = 7 moves" => {
        let moves = hanoi(3, 'A', 'C', 'B');
        assert_eq!(moves.len(), 7);
        assert_eq!(moves[0], "A -> C");
        assert_eq!(moves[6], "A -> C");
    },

    "number of moves = 2^n - 1" => {
        for n in 1..=8 {
            let moves = hanoi(n, 'A', 'C', 'B');
            assert_eq!(moves.len(), (1 << n) - 1, "wrong count for n={}", n);
        }
    },

    "4 disks = 15 moves" => {
        let moves = hanoi(4, 'A', 'C', 'B');
        assert_eq!(moves.len(), 15);
        // First move should be A -> B (moving smallest disk to aux)
        assert_eq!(moves[0], "A -> B");
        // Last move should be A -> C (moving smallest disk to target... actually B -> C)
        assert_eq!(moves[14], "B -> C");
    },
}

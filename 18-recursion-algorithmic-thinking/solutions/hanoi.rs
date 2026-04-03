/// # Tower of Hanoi Kata -- Solution
///
/// Classic recursive solution. 2^n - 1 moves for n disks.

use kata_harness::run_tests;

/// Solve the Tower of Hanoi for n disks.
fn hanoi(n: u32, from: char, to: char, aux: char) -> Vec<String> {
    if n == 0 {
        return Vec::new();
    }
    let mut moves = Vec::new();
    // Move n-1 disks from `from` to `aux`, using `to` as auxiliary
    moves.extend(hanoi(n - 1, from, aux, to));
    // Move the largest disk from `from` to `to`
    moves.push(format!("{} -> {}", from, to));
    // Move n-1 disks from `aux` to `to`, using `from` as auxiliary
    moves.extend(hanoi(n - 1, aux, to, from));
    moves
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
        assert_eq!(moves[0], "A -> B");
        assert_eq!(moves[14], "B -> C");
    },
}

/// # Maze Kata
///
/// Solve mazes using BFS (shortest path) and flood fill (reachability).
/// A maze is a 2D grid where true = passable, false = wall.
///
/// ## Functions to implement:
/// - `solve_maze(maze, start, end) -> Option<Vec<(usize, usize)>>`
///   BFS shortest path from start to end. Returns path including start and end.
/// - `count_reachable(maze, start) -> usize`
///   Flood fill: count all passable cells reachable from start.
///
/// ## Hints:
/// - Use BFS with a queue of (row, col) positions
/// - Track visited cells with a 2D Vec<Vec<bool>>
/// - For solve_maze, track the parent of each cell to reconstruct the path
/// - Neighbors: up, down, left, right (4-connected)
/// - Check bounds and that the cell is passable before visiting
///
/// ## Tests: 8

use kata_harness::run_tests;
use std::collections::VecDeque;

/// Find the shortest path through the maze from start to end using BFS.
/// `maze[row][col]` is true if the cell is passable, false if it's a wall.
/// Returns the path as a list of (row, col) positions including start and end.
/// Returns None if no path exists.
fn solve_maze(
    _maze: &[Vec<bool>],
    _start: (usize, usize),
    _end: (usize, usize),
) -> Option<Vec<(usize, usize)>> {
    // TODO: BFS from start, tracking parent of each cell
    // TODO: when end is reached, reconstruct path by following parents back
    let _ = VecDeque::<(usize, usize)>::new(); // hint
    todo!()
}

/// Count the number of passable cells reachable from start (including start).
/// Uses BFS flood fill.
fn count_reachable(_maze: &[Vec<bool>], _start: (usize, usize)) -> usize {
    // TODO: BFS from start, count all visited passable cells
    todo!()
}

// --- Tests ---

run_tests! {
    "Maze Solver",

    "solve simple maze" => {
        // . .
        // . .
        let maze = vec![
            vec![true, true],
            vec![true, true],
        ];
        let path = solve_maze(&maze, (0, 0), (1, 1)).unwrap();
        assert_eq!(path[0], (0, 0));
        assert_eq!(*path.last().unwrap(), (1, 1));
        assert_eq!(path.len(), 3); // shortest is 3 steps
    },

    "solve maze with walls" => {
        // . # .
        // . . .
        // . # .
        let maze = vec![
            vec![true, false, true],
            vec![true, true,  true],
            vec![true, false, true],
        ];
        let path = solve_maze(&maze, (0, 0), (0, 2)).unwrap();
        assert_eq!(path[0], (0, 0));
        assert_eq!(*path.last().unwrap(), (0, 2));
    },

    "solve maze no path" => {
        // . # .
        // # # .
        // . . .
        let maze = vec![
            vec![true,  false, true],
            vec![false, false, true],
            vec![true,  true,  true],
        ];
        let result = solve_maze(&maze, (0, 0), (2, 2));
        assert!(result.is_none());
    },

    "solve maze start equals end" => {
        let maze = vec![vec![true]];
        let path = solve_maze(&maze, (0, 0), (0, 0)).unwrap();
        assert_eq!(path, vec![(0, 0)]);
    },

    "solve maze shortest path" => {
        // . . . . .
        // # # # . .
        // . . . . .
        let maze = vec![
            vec![true,  true,  true,  true, true],
            vec![false, false, false, true, true],
            vec![true,  true,  true,  true, true],
        ];
        let path = solve_maze(&maze, (0, 0), (2, 0)).unwrap();
        // Shortest path goes right, down, down, left
        assert!(path.len() <= 9); // must find a reasonably short path
    },

    "count_reachable open grid" => {
        let maze = vec![
            vec![true, true, true],
            vec![true, true, true],
            vec![true, true, true],
        ];
        assert_eq!(count_reachable(&maze, (0, 0)), 9);
    },

    "count_reachable with walls" => {
        // . # .
        // . # .
        // . . .
        let maze = vec![
            vec![true,  false, true],
            vec![true,  false, true],
            vec![true,  true,  true],
        ];
        assert_eq!(count_reachable(&maze, (0, 0)), 7);
        // (0,0), (1,0), (2,0), (2,1), (2,2), (1,2), (0,2)
    },

    "count_reachable isolated" => {
        // . #
        // # .
        let maze = vec![
            vec![true, false],
            vec![false, true],
        ];
        assert_eq!(count_reachable(&maze, (0, 0)), 1); // only start cell
    },
}

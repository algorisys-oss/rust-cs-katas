/// # Maze Kata -- Solution
///
/// BFS shortest path and flood fill on 2D grids.

use kata_harness::run_tests;
use std::collections::VecDeque;

fn solve_maze(
    maze: &[Vec<bool>],
    start: (usize, usize),
    end: (usize, usize),
) -> Option<Vec<(usize, usize)>> {
    if start == end {
        return Some(vec![start]);
    }

    let rows = maze.len();
    let cols = maze[0].len();
    let mut visited = vec![vec![false; cols]; rows];
    let mut parent: Vec<Vec<Option<(usize, usize)>>> = vec![vec![None; cols]; rows];
    let mut queue = VecDeque::new();

    visited[start.0][start.1] = true;
    queue.push_back(start);

    let directions: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

    while let Some((r, c)) = queue.pop_front() {
        for &(dr, dc) in &directions {
            let nr = r as isize + dr;
            let nc = c as isize + dc;
            if nr < 0 || nc < 0 {
                continue;
            }
            let nr = nr as usize;
            let nc = nc as usize;
            if nr >= rows || nc >= cols {
                continue;
            }
            if !maze[nr][nc] || visited[nr][nc] {
                continue;
            }
            visited[nr][nc] = true;
            parent[nr][nc] = Some((r, c));
            if (nr, nc) == end {
                // Reconstruct path
                let mut path = vec![end];
                let mut cur = end;
                while cur != start {
                    cur = parent[cur.0][cur.1].unwrap();
                    path.push(cur);
                }
                path.reverse();
                return Some(path);
            }
            queue.push_back((nr, nc));
        }
    }
    None
}

fn count_reachable(maze: &[Vec<bool>], start: (usize, usize)) -> usize {
    let rows = maze.len();
    let cols = maze[0].len();
    let mut visited = vec![vec![false; cols]; rows];
    let mut queue = VecDeque::new();
    let mut count = 0;

    visited[start.0][start.1] = true;
    queue.push_back(start);

    let directions: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

    while let Some((r, c)) = queue.pop_front() {
        count += 1;
        for &(dr, dc) in &directions {
            let nr = r as isize + dr;
            let nc = c as isize + dc;
            if nr < 0 || nc < 0 {
                continue;
            }
            let nr = nr as usize;
            let nc = nc as usize;
            if nr >= rows || nc >= cols {
                continue;
            }
            if !maze[nr][nc] || visited[nr][nc] {
                continue;
            }
            visited[nr][nc] = true;
            queue.push_back((nr, nc));
        }
    }
    count
}

// --- Tests ---

run_tests! {
    "Maze Solver",

    "solve simple maze" => {
        let maze = vec![
            vec![true, true],
            vec![true, true],
        ];
        let path = solve_maze(&maze, (0, 0), (1, 1)).unwrap();
        assert_eq!(path[0], (0, 0));
        assert_eq!(*path.last().unwrap(), (1, 1));
        assert_eq!(path.len(), 3);
    },

    "solve maze with walls" => {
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
        let maze = vec![
            vec![true,  true,  true,  true, true],
            vec![false, false, false, true, true],
            vec![true,  true,  true,  true, true],
        ];
        let path = solve_maze(&maze, (0, 0), (2, 0)).unwrap();
        assert!(path.len() <= 9);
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
        let maze = vec![
            vec![true,  false, true],
            vec![true,  false, true],
            vec![true,  true,  true],
        ];
        assert_eq!(count_reachable(&maze, (0, 0)), 7);
    },

    "count_reachable isolated" => {
        let maze = vec![
            vec![true, false],
            vec![false, true],
        ];
        assert_eq!(count_reachable(&maze, (0, 0)), 1);
    },
}

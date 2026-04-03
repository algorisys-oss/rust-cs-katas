/// # Graph Kata
///
/// Implement a graph using adjacency lists, with BFS, DFS, and connectivity.
///
/// ## Types to implement:
/// - `Graph { adj: Vec<Vec<usize>>, directed: bool }`
///
/// ## Methods to implement:
/// - `Graph::new(num_vertices: usize, directed: bool) -> Self`
/// - `Graph::add_edge(&mut self, from: usize, to: usize)`
/// - `Graph::neighbors(&self, v: usize) -> &[usize]`
/// - `Graph::num_vertices(&self) -> usize`
/// - `Graph::bfs(&self, start: usize) -> Vec<usize>` -- BFS traversal order
/// - `Graph::dfs(&self, start: usize) -> Vec<usize>` -- DFS traversal order
/// - `Graph::has_path(&self, from: usize, to: usize) -> bool`
/// - `Graph::connected_components(&self) -> usize` -- undirected only
///
/// ## Hints:
/// - BFS: use VecDeque as queue, track visited with Vec<bool>
/// - DFS: use Vec as stack (or recursion), track visited
/// - connected_components: run BFS/DFS from each unvisited vertex, count groups
///
/// ## Tests: 12

use kata_harness::run_tests;
use std::collections::VecDeque;

/// An adjacency-list graph. If `directed` is false, add_edge adds both directions.
struct Graph {
    adj: Vec<Vec<usize>>,
    directed: bool,
}

impl Graph {
    /// Create a graph with `num_vertices` vertices and no edges.
    fn new(_num_vertices: usize, _directed: bool) -> Self {
        // TODO: initialize adj with empty vecs for each vertex
        todo!()
    }

    /// Add an edge from `from` to `to`. If undirected, also add `to` -> `from`.
    fn add_edge(&mut self, _from: usize, _to: usize) {
        // TODO: push to adjacency list (both directions if undirected)
        todo!()
    }

    /// Return the neighbors of vertex `v`.
    fn neighbors(&self, _v: usize) -> &[usize] {
        // TODO: return &self.adj[v]
        todo!()
    }

    /// Return the number of vertices.
    fn num_vertices(&self) -> usize {
        // TODO: return adj.len()
        todo!()
    }

    /// Breadth-first search from `start`. Returns vertices in BFS visit order.
    fn bfs(&self, _start: usize) -> Vec<usize> {
        // TODO: use VecDeque, visited array, process neighbors level by level
        let _ = VecDeque::<usize>::new(); // hint: use this as queue
        todo!()
    }

    /// Depth-first search from `start`. Returns vertices in DFS visit order.
    fn dfs(&self, _start: usize) -> Vec<usize> {
        // TODO: use Vec as stack, visited array, push neighbors, pop and visit
        todo!()
    }

    /// Check if there is a path from `from` to `to`.
    fn has_path(&self, _from: usize, _to: usize) -> bool {
        // TODO: run BFS or DFS from `from`, check if `to` is visited
        todo!()
    }

    /// Count the number of connected components (undirected graphs only).
    fn connected_components(&self) -> usize {
        // TODO: for each unvisited vertex, run BFS/DFS, increment counter
        todo!()
    }
}

// --- Tests ---

run_tests! {
    "Graph (Adjacency List)",

    "new graph has correct size" => {
        let g = Graph::new(5, false);
        assert_eq!(g.num_vertices(), 5);
    },

    "add_edge undirected" => {
        let mut g = Graph::new(3, false);
        g.add_edge(0, 1);
        assert!(g.neighbors(0).contains(&1));
        assert!(g.neighbors(1).contains(&0));
    },

    "add_edge directed" => {
        let mut g = Graph::new(3, true);
        g.add_edge(0, 1);
        assert!(g.neighbors(0).contains(&1));
        assert!(!g.neighbors(1).contains(&0));
    },

    "bfs simple path" => {
        let mut g = Graph::new(4, false);
        g.add_edge(0, 1);
        g.add_edge(1, 2);
        g.add_edge(2, 3);
        let order = g.bfs(0);
        assert_eq!(order, vec![0, 1, 2, 3]);
    },

    "bfs branching" => {
        let mut g = Graph::new(4, false);
        g.add_edge(0, 1);
        g.add_edge(0, 2);
        g.add_edge(1, 3);
        let order = g.bfs(0);
        assert_eq!(order[0], 0);
        assert_eq!(order.len(), 4);
        // 1 and 2 should come before 3
        let pos1 = order.iter().position(|&x| x == 1).unwrap();
        let pos2 = order.iter().position(|&x| x == 2).unwrap();
        let pos3 = order.iter().position(|&x| x == 3).unwrap();
        assert!(pos1 < pos3);
        assert!(pos2 < pos3);
    },

    "dfs visits all reachable" => {
        let mut g = Graph::new(4, false);
        g.add_edge(0, 1);
        g.add_edge(1, 2);
        g.add_edge(2, 3);
        let order = g.dfs(0);
        assert_eq!(order.len(), 4);
        assert_eq!(order[0], 0);
    },

    "dfs directed does not visit unreachable" => {
        let mut g = Graph::new(3, true);
        g.add_edge(0, 1);
        // 2 is not reachable from 0
        let order = g.dfs(0);
        assert_eq!(order.len(), 2);
        assert!(!order.contains(&2));
    },

    "has_path true" => {
        let mut g = Graph::new(4, true);
        g.add_edge(0, 1);
        g.add_edge(1, 2);
        g.add_edge(2, 3);
        assert!(g.has_path(0, 3));
    },

    "has_path false" => {
        let mut g = Graph::new(4, true);
        g.add_edge(0, 1);
        g.add_edge(2, 3);
        assert!(!g.has_path(0, 3));
    },

    "has_path self" => {
        let g = Graph::new(3, false);
        assert!(g.has_path(0, 0));
    },

    "connected_components single" => {
        let mut g = Graph::new(4, false);
        g.add_edge(0, 1);
        g.add_edge(1, 2);
        g.add_edge(2, 3);
        assert_eq!(g.connected_components(), 1);
    },

    "connected_components multiple" => {
        let mut g = Graph::new(6, false);
        g.add_edge(0, 1);
        g.add_edge(1, 2);
        // 3 is isolated
        g.add_edge(4, 5);
        assert_eq!(g.connected_components(), 3); // {0,1,2}, {3}, {4,5}
    },
}

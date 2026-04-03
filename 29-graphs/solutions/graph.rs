/// # Graph Kata -- Solution
///
/// Adjacency list graph with BFS, DFS, and connectivity.

use kata_harness::run_tests;
use std::collections::VecDeque;

struct Graph {
    adj: Vec<Vec<usize>>,
    directed: bool,
}

impl Graph {
    fn new(num_vertices: usize, directed: bool) -> Self {
        Graph {
            adj: vec![Vec::new(); num_vertices],
            directed,
        }
    }

    fn add_edge(&mut self, from: usize, to: usize) {
        self.adj[from].push(to);
        if !self.directed {
            self.adj[to].push(from);
        }
    }

    fn neighbors(&self, v: usize) -> &[usize] {
        &self.adj[v]
    }

    fn num_vertices(&self) -> usize {
        self.adj.len()
    }

    fn bfs(&self, start: usize) -> Vec<usize> {
        let n = self.adj.len();
        let mut visited = vec![false; n];
        let mut order = Vec::new();
        let mut queue = VecDeque::new();

        visited[start] = true;
        queue.push_back(start);

        while let Some(v) = queue.pop_front() {
            order.push(v);
            for &neighbor in &self.adj[v] {
                if !visited[neighbor] {
                    visited[neighbor] = true;
                    queue.push_back(neighbor);
                }
            }
        }
        order
    }

    fn dfs(&self, start: usize) -> Vec<usize> {
        let n = self.adj.len();
        let mut visited = vec![false; n];
        let mut order = Vec::new();
        let mut stack = vec![start];

        while let Some(v) = stack.pop() {
            if visited[v] {
                continue;
            }
            visited[v] = true;
            order.push(v);
            // Push neighbors in reverse so we visit the first neighbor first
            for &neighbor in self.adj[v].iter().rev() {
                if !visited[neighbor] {
                    stack.push(neighbor);
                }
            }
        }
        order
    }

    fn has_path(&self, from: usize, to: usize) -> bool {
        if from == to {
            return true;
        }
        self.bfs(from).contains(&to)
    }

    fn connected_components(&self) -> usize {
        let n = self.adj.len();
        let mut visited = vec![false; n];
        let mut count = 0;

        for i in 0..n {
            if !visited[i] {
                count += 1;
                // BFS to mark all vertices in this component
                let mut queue = VecDeque::new();
                visited[i] = true;
                queue.push_back(i);
                while let Some(v) = queue.pop_front() {
                    for &neighbor in &self.adj[v] {
                        if !visited[neighbor] {
                            visited[neighbor] = true;
                            queue.push_back(neighbor);
                        }
                    }
                }
            }
        }
        count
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
        g.add_edge(4, 5);
        assert_eq!(g.connected_components(), 3);
    },
}

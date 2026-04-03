/// # Topological Sort and Union-Find Kata -- Solution
///
/// Kahn's algorithm for topological sort, union-find with path compression.

use kata_harness::run_tests;
use std::collections::VecDeque;

fn topo_sort(num_vertices: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let mut adj = vec![Vec::new(); num_vertices];
    let mut in_degree = vec![0usize; num_vertices];

    for &(from, to) in edges {
        adj[from].push(to);
        in_degree[to] += 1;
    }

    let mut queue = VecDeque::new();
    for v in 0..num_vertices {
        if in_degree[v] == 0 {
            queue.push_back(v);
        }
    }

    let mut result = Vec::new();
    while let Some(v) = queue.pop_front() {
        result.push(v);
        for &neighbor in &adj[v] {
            in_degree[neighbor] -= 1;
            if in_degree[neighbor] == 0 {
                queue.push_back(neighbor);
            }
        }
    }

    if result.len() == num_vertices {
        Some(result)
    } else {
        None
    }
}

struct UnionFind {
    parent: Vec<usize>,
    rank: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        UnionFind {
            parent: (0..n).collect(),
            rank: vec![0; n],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    fn union(&mut self, x: usize, y: usize) -> bool {
        let rx = self.find(x);
        let ry = self.find(y);
        if rx == ry {
            return false;
        }
        if self.rank[rx] < self.rank[ry] {
            self.parent[rx] = ry;
        } else if self.rank[rx] > self.rank[ry] {
            self.parent[ry] = rx;
        } else {
            self.parent[ry] = rx;
            self.rank[rx] += 1;
        }
        true
    }

    fn connected(&mut self, x: usize, y: usize) -> bool {
        self.find(x) == self.find(y)
    }
}

// --- Tests ---

run_tests! {
    "Topological Sort & Union-Find",

    "topo_sort linear chain" => {
        let result = topo_sort(4, &[(0, 1), (1, 2), (2, 3)]).unwrap();
        assert_eq!(result, vec![0, 1, 2, 3]);
    },

    "topo_sort diamond" => {
        let result = topo_sort(4, &[(0, 1), (0, 2), (1, 3), (2, 3)]).unwrap();
        assert_eq!(result[0], 0);
        assert_eq!(result[3], 3);
    },

    "topo_sort detects cycle" => {
        let result = topo_sort(3, &[(0, 1), (1, 2), (2, 0)]);
        assert!(result.is_none());
    },

    "topo_sort empty graph" => {
        let result = topo_sort(3, &[]).unwrap();
        assert_eq!(result.len(), 3);
    },

    "union_find initially disconnected" => {
        let mut uf = UnionFind::new(5);
        assert!(!uf.connected(0, 1));
        assert!(!uf.connected(2, 4));
    },

    "union_find connect elements" => {
        let mut uf = UnionFind::new(5);
        assert!(uf.union(0, 1));
        assert!(uf.connected(0, 1));
        assert!(!uf.connected(0, 2));
    },

    "union_find transitive" => {
        let mut uf = UnionFind::new(5);
        uf.union(0, 1);
        uf.union(1, 2);
        assert!(uf.connected(0, 2));
    },

    "union_find already connected" => {
        let mut uf = UnionFind::new(5);
        uf.union(0, 1);
        assert!(!uf.union(0, 1));
    },
}

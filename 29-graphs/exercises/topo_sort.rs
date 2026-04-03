/// # Topological Sort and Union-Find Kata
///
/// Implement topological sort for DAGs and union-find for disjoint sets.
///
/// ## Functions/Types to implement:
/// - `fn topo_sort(num_vertices: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>>`
///   Returns None if the graph has a cycle.
/// - `struct UnionFind { parent: Vec<usize>, rank: Vec<usize> }`
/// - `UnionFind::new(n: usize) -> Self`
/// - `UnionFind::find(&mut self, x: usize) -> usize` -- with path compression
/// - `UnionFind::union(&mut self, x: usize, y: usize) -> bool` -- returns false if already connected
/// - `UnionFind::connected(&mut self, x: usize, y: usize) -> bool`
///
/// ## Hints:
/// - topo_sort: use Kahn's algorithm (BFS with in-degree tracking)
///   1. compute in-degree for each vertex
///   2. add all vertices with in-degree 0 to a queue
///   3. pop from queue, add to result, decrement neighbors' in-degrees
///   4. if result.len() != num_vertices, there's a cycle
/// - find with path compression: make every node point directly to root
/// - union by rank: attach shorter tree under taller tree
///
/// ## Tests: 8

use kata_harness::run_tests;
use std::collections::VecDeque;

/// Topological sort using Kahn's algorithm (BFS-based).
/// Returns None if the graph contains a cycle.
/// Edges are (from, to) pairs.
fn topo_sort(_num_vertices: usize, _edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    // TODO: build adjacency list and in-degree array from edges
    // TODO: enqueue all vertices with in-degree 0
    // TODO: BFS: pop vertex, add to result, decrement neighbors' in-degrees
    // TODO: if neighbor's in-degree becomes 0, enqueue it
    // TODO: if result.len() != num_vertices, return None (cycle detected)
    let _ = VecDeque::<usize>::new(); // hint
    todo!()
}

/// Disjoint-set (Union-Find) data structure with path compression and union
/// by rank. Nearly O(1) amortized per operation.
struct UnionFind {
    parent: Vec<usize>,
    rank: Vec<usize>,
}

impl UnionFind {
    /// Create a new UnionFind where each element is its own set.
    fn new(_n: usize) -> Self {
        // TODO: parent[i] = i, rank[i] = 0 for all i
        todo!()
    }

    /// Find the root representative of the set containing `x`.
    /// Uses path compression: every node on the path points directly to root.
    fn find(&mut self, _x: usize) -> usize {
        // TODO: if parent[x] != x, recursively find root, set parent[x] = root
        todo!()
    }

    /// Merge the sets containing `x` and `y`.
    /// Returns true if they were in different sets (merge happened).
    /// Returns false if they were already in the same set.
    fn union(&mut self, _x: usize, _y: usize) -> bool {
        // TODO: find roots of x and y
        // TODO: if same root, return false
        // TODO: attach smaller-rank tree under larger-rank tree
        todo!()
    }

    /// Check if `x` and `y` are in the same set.
    fn connected(&mut self, _x: usize, _y: usize) -> bool {
        // TODO: find(x) == find(y)
        todo!()
    }
}

// --- Tests ---

run_tests! {
    "Topological Sort & Union-Find",

    "topo_sort linear chain" => {
        // 0 -> 1 -> 2 -> 3
        let result = topo_sort(4, &[(0, 1), (1, 2), (2, 3)]).unwrap();
        assert_eq!(result, vec![0, 1, 2, 3]);
    },

    "topo_sort diamond" => {
        // 0 -> 1, 0 -> 2, 1 -> 3, 2 -> 3
        let result = topo_sort(4, &[(0, 1), (0, 2), (1, 3), (2, 3)]).unwrap();
        assert_eq!(result[0], 0);
        assert_eq!(result[3], 3);
        // 1 and 2 can be in either order
    },

    "topo_sort detects cycle" => {
        // 0 -> 1 -> 2 -> 0 (cycle)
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
        assert!(uf.union(0, 1));  // true: they were separate
        assert!(uf.connected(0, 1));
        assert!(!uf.connected(0, 2));
    },

    "union_find transitive" => {
        let mut uf = UnionFind::new(5);
        uf.union(0, 1);
        uf.union(1, 2);
        assert!(uf.connected(0, 2)); // transitive through 1
    },

    "union_find already connected" => {
        let mut uf = UnionFind::new(5);
        uf.union(0, 1);
        assert!(!uf.union(0, 1)); // false: already in same set
    },
}

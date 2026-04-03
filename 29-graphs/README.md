# Module 29: Graphs

## Graphs from First Principles

A **graph** is a collection of **vertices** (nodes) connected by **edges**.
Graphs model relationships: cities connected by roads, web pages connected by
links, tasks connected by dependencies, friends in a social network.

```
Undirected Graph:          Directed Graph (Digraph):

    0 --- 1                    0 --> 1
    |     |                    |     |
    |     |                    v     v
    3 --- 2                    3 <-- 2
```

Key terminology:
- **Vertex (node)**: a point in the graph
- **Edge**: a connection between two vertices
- **Directed**: edges have a direction (A -> B is not the same as B -> A)
- **Undirected**: edges go both ways (A -- B means A -> B and B -> A)
- **Path**: a sequence of vertices connected by edges
- **Cycle**: a path that starts and ends at the same vertex
- **Connected**: there is a path between every pair of vertices

## How to Store a Graph

### Adjacency Matrix

A 2D grid where `matrix[i][j] = true` means there's an edge from i to j.

```
    0  1  2  3
0 [ .  1  .  1 ]     0 -- 1
1 [ 1  .  1  . ]     |    |
2 [ .  1  .  1 ]     3 -- 2
3 [ 1  .  1  . ]
```

- Space: O(V^2)  -- wasteful for sparse graphs
- Edge lookup: O(1)
- Good for dense graphs (many edges)

### Adjacency List

Each vertex stores a list of its neighbors.

```
0: [1, 3]        0 -- 1
1: [0, 2]        |    |
2: [1, 3]        3 -- 2
3: [0, 2]
```

- Space: O(V + E)  -- efficient for sparse graphs
- Edge lookup: O(degree)
- Good for most real-world graphs (which are sparse)

We'll use adjacency lists: `Vec<Vec<usize>>`.

## Breadth-First Search (BFS)

Visit all vertices at distance 1 first, then distance 2, then distance 3...
Uses a **queue** (FIFO).

```
Start at 0:

    0 --- 1 --- 4
    |     |
    3 --- 2

Queue: [0]      Visit: [0]
Queue: [1, 3]   Visit: [0, 1, 3]     (neighbors of 0)
Queue: [3, 2, 4] Visit: [0, 1, 3, 2, 4]  (neighbors of 1)
Queue: [2, 4]   Visit: [0, 1, 3, 2, 4]  (3's neighbors already visited)
...

BFS order: 0, 1, 3, 2, 4
```

BFS finds **shortest paths** in unweighted graphs.

## Depth-First Search (DFS)

Go as deep as possible before backtracking. Uses a **stack** (LIFO) or
recursion.

```
Start at 0:

    0 --- 1 --- 4
    |     |
    3 --- 2

Stack: [0]      Visit: [0]
Stack: [3, 1]   Visit: [0, 1]       (push neighbors, pop 1)
Stack: [3, 4, 2] Visit: [0, 1, 2]  (push neighbors of 1, pop 2)
Stack: [3, 4]   Visit: [0, 1, 2, 3] (push neighbors of 2, pop 3)
Stack: [4]      Visit: [0, 1, 2, 3, 4]

DFS order: 0, 1, 2, 3, 4
```

DFS is useful for: cycle detection, topological sorting, finding connected
components, maze solving.

## Topological Sort

For a **directed acyclic graph (DAG)**, a topological sort orders vertices so
that for every edge u -> v, u comes before v.

```
    0 --> 1 --> 3
    |           ^
    v           |
    2 ----------+

Topological order: 0, 1, 2, 3  or  0, 2, 1, 3
(multiple valid orderings exist)
```

If the graph has a cycle, no topological ordering exists.

Use case: build systems (compile dependencies in order), task scheduling.

## Union-Find (Disjoint Set)

Tracks which elements belong to the same group. Two operations:
- **Find**: which group does element x belong to?
- **Union**: merge the groups of x and y

```
Initially:  {0} {1} {2} {3} {4}   (each in own group)
union(0,1): {0,1} {2} {3} {4}
union(2,3): {0,1} {2,3} {4}
union(1,3): {0,1,2,3} {4}

find(0) == find(3)?  YES (same group)
find(0) == find(4)?  NO  (different groups)
```

Optimizations:
- **Path compression**: make every node point directly to root during find
- **Union by rank**: attach shorter tree under taller tree

With both optimizations, operations are nearly O(1) amortized.

## Maze Solving with BFS

A maze is just a graph where each passable cell is a vertex and adjacent
passable cells are connected by edges. BFS finds the shortest path.

```
Maze (. = passable, # = wall):

  . . # . .
  # . # . #
  . . . . .
  . # # # .
  . . . . .

BFS from (0,0) to (4,4) finds shortest path.
```

## Exercises

| Exercise | Binary | What you'll build |
|----------|--------|-------------------|
| `graph.rs` | `ex-graph` | Adjacency list graph with BFS, DFS, connectivity |
| `topo_sort.rs` | `ex-topo-sort` | Topological sort and Union-Find |
| `maze.rs` | `ex-maze` | Maze solver using BFS, flood fill |

Run an exercise:
```bash
cargo run --bin ex-graph -p kata-29-graphs
```

Run the solution:
```bash
cargo run --bin sol-graph -p kata-29-graphs
```

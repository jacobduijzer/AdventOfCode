pub(super) fn solve(part: u8, input: &str) -> Option<String> {
    match part {
        1 => Some(solve_part1(input)),
        2 => Some(solve_part2(input)),
        _ => None,
    }
}

pub fn solve_part1(input: &str) -> String {
    let mut board: Vec<Vec<u8>> = input.lines().map(|line| line.as_bytes().to_vec()).collect();

    loop {
        let mut changed = false;
        for row in 0..board.len() {
            for col in 0..board[row].len() {
                if board[row][col] == b'.' {
                    if let Some(tile) = deduce_tile(&board, row, col) {
                        board[row][col] = tile;
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }

    print_time(&board).to_string()
}

fn print_time(board: &[Vec<u8>]) -> u64 {
    let mut total = 0;
    for (row, tiles) in board.iter().enumerate() {
        for (col, tile) in tiles.iter().enumerate() {
            if let Some((_, _, cost)) = TRACES.iter().find(|(symbol, _, _)| symbol == tile) {
                total += cost * (1 + row as u64 + 1000 * col as u64);
            }
        }
    }
    total
}

const UP: u8 = 1;
const DOWN: u8 = 2;
const LEFT: u8 = 4;
const RIGHT: u8 = 8;

// Each trace has a symbol, a set of open ends, and a base print cost.
const TRACES: [(u8, u8, u64); 6] = [
    (b'|', UP | DOWN, 2),
    (b'-', LEFT | RIGHT, 3),
    (b'F', DOWN | RIGHT, 5),
    (b'7', DOWN | LEFT, 7),
    (b'L', UP | RIGHT, 11),
    (b'J', UP | LEFT, 13),
];

fn deduce_tile(board: &[Vec<u8>], row: usize, col: usize) -> Option<u8> {
    let mut required = 0;
    let mut blocked = 0;
    for (dr, dc, side, opposite) in [
        (-1, 0, UP, DOWN),
        (1, 0, DOWN, UP),
        (0, -1, LEFT, RIGHT),
        (0, 1, RIGHT, LEFT),
    ] {
        let neighbor = row
            .checked_add_signed(dr)
            .and_then(|r| board.get(r))
            .and_then(|tiles| col.checked_add_signed(dc).and_then(|c| tiles.get(c)))
            .copied();
        match neighbor {
            Some(b'.') => {}
            Some(tile)
                if TRACES
                    .iter()
                    .any(|&(symbol, ends, _)| symbol == tile && ends & opposite != 0) =>
            {
                required |= side;
            }
            _ => blocked |= side,
        }
    }

    let mut fits = TRACES
        .iter()
        .filter(|&&(_, ends, _)| ends & required == required && ends & blocked == 0);
    let &(symbol, _, _) = fits.next()?;
    if fits.next().is_none() {
        Some(symbol)
    } else {
        None
    }
}

pub fn solve_part2(input: &str) -> String {
    let mut board: Vec<Vec<u8>> = input.lines().map(|line| line.as_bytes().to_vec()).collect();
    let height = board.len();
    let width = board[0].len();
    let mut circuit = Circuit {
        edges: Vec::new(),
        incident: vec![Vec::new(); height * width],
        trace_count: board.iter().flatten().filter(|&&tile| tile != b'#').count(),
    };

    // Faces are the squares between four grid positions, plus a shared outside face.
    // Where the board has no edge, the faces on either side are already connected.
    let stride = width + 1;
    let mut faces = Components::new((height + 1) * stride);
    for row in 0..=height {
        for col in 0..=width {
            if row == 0 || row == height || col == 0 || col == width {
                faces.join(0, row * stride + col);
            }
        }
    }

    let mut initial = Vec::new();
    for row in 0..height {
        for col in 0..width {
            let face = row * stride + col;
            let vertex = row * width + col;
            for (dr, dc, sides, adjacent_faces) in [
                (0, 1, [RIGHT, LEFT], [face + 1, face + stride + 1]),
                (1, 0, [DOWN, UP], [face + stride, face + stride + 1]),
            ] {
                if row + dr == height || col + dc == width {
                    continue;
                }
                let tiles = [board[row][col], board[row + dr][col + dc]];
                if tiles.contains(&b'#') {
                    faces.join(adjacent_faces[0], adjacent_faces[1]);
                    continue;
                }
                let id = circuit.edges.len();
                let vertices = [vertex, vertex + dr * width + dc];
                for v in vertices {
                    circuit.incident[v].push(id);
                }
                circuit.edges.push(Edge {
                    vertices,
                    sides,
                    faces: adjacent_faces,
                });
                for (tile, side) in tiles.into_iter().zip(sides) {
                    if let Some(&(_, ends, _)) = TRACES.iter().find(|&&(symbol, _, _)| symbol == tile)
                    {
                        initial.push((id, ends & side != 0));
                    }
                }
            }
        }
    }

    let mut state = CircuitState {
        edges: vec![None; circuit.edges.len()],
        chosen: vec![0; height * width],
        available: circuit.incident.iter().map(Vec::len).collect(),
        paths: Components::new(height * width),
        faces,
    };
    for (row, tiles) in board.iter().enumerate() {
        for (col, tile) in tiles.iter().enumerate() {
            if *tile != b'#' {
                assert!(circuit.propagate_vertex(&state, row * width + col, &mut initial));
            }
        }
    }
    assert!(circuit.propagate(&mut state, initial));
    let solved = circuit.search(state).expect("no single circuit fits the board");

    let mut ends = vec![0; height * width];
    for (edge, selected) in circuit.edges.iter().zip(solved.edges) {
        if selected == Some(true) {
            for (vertex, side) in edge.vertices.into_iter().zip(edge.sides) {
                ends[vertex] |= side;
            }
        }
    }
    for (vertex, mask) in ends.into_iter().enumerate() {
        if mask != 0 {
            let &(symbol, _, _) = TRACES.iter().find(|&&(_, sides, _)| sides == mask).unwrap();
            board[vertex / width][vertex % width] = symbol;
        }
    }
    print_time(&board).to_string()
}

struct Edge {
    vertices: [usize; 2],
    sides: [u8; 2],
    faces: [usize; 2],
}

struct Circuit {
    edges: Vec<Edge>,
    incident: Vec<Vec<usize>>,
    trace_count: usize,
}

#[derive(Clone)]
struct CircuitState {
    edges: Vec<Option<bool>>,
    chosen: Vec<usize>,
    available: Vec<usize>,
    paths: Components,
    faces: Components,
}

impl Circuit {
    fn propagate_vertex(
        &self,
        state: &CircuitState,
        vertex: usize,
        pending: &mut Vec<(usize, bool)>,
    ) -> bool {
        let chosen = state.chosen[vertex];
        let available = state.available[vertex];
        if chosen > 2 || available < 2 {
            return false;
        }
        if chosen == 2 || available == 2 {
            for &id in &self.incident[vertex] {
                if state.edges[id].is_none() {
                    pending.push((id, chosen != 2));
                }
            }
        }
        true
    }

    fn closes_small_loop(&self, state: &CircuitState, edge: &Edge) -> bool {
        let [a, b] = edge.vertices.map(|v| state.paths.root(v));
        a == b && state.paths.size[a] < self.trace_count
    }

    fn disconnects_board(&self, state: &CircuitState, edge: &Edge) -> bool {
        let [a, b] = edge.faces.map(|f| state.faces.root(f));
        // Removing this edge would close a ring of removed edges in the dual
        // graph, cutting the trace vertices on one side off from the others.
        a == b
    }

    fn propagate(&self, state: &mut CircuitState, mut pending: Vec<(usize, bool)>) -> bool {
        loop {
            while let Some((id, select)) = pending.pop() {
                if let Some(previous) = state.edges[id] {
                    if previous != select {
                        return false;
                    }
                    continue;
                }
                let edge = &self.edges[id];
                if select {
                    if self.closes_small_loop(state, edge) {
                        return false;
                    }
                    state.paths.join(edge.vertices[0], edge.vertices[1]);
                } else {
                    if self.disconnects_board(state, edge) {
                        return false;
                    }
                    state.faces.join(edge.faces[0], edge.faces[1]);
                }
                state.edges[id] = Some(select);
                for vertex in edge.vertices {
                    if select {
                        state.chosen[vertex] += 1;
                    } else {
                        state.available[vertex] -= 1;
                    }
                    if !self.propagate_vertex(state, vertex, &mut pending) {
                        return false;
                    }
                }
            }

            for (id, edge) in self.edges.iter().enumerate() {
                if state.edges[id].is_none() {
                    if self.closes_small_loop(state, edge) {
                        pending.push((id, false));
                    }
                    if self.disconnects_board(state, edge) {
                        pending.push((id, true));
                    }
                }
            }
            if pending.is_empty() {
                return true;
            }
        }
    }

    fn search(&self, state: CircuitState) -> Option<CircuitState> {
        let id = self
            .edges
            .iter()
            .enumerate()
            .filter(|&(id, _)| state.edges[id].is_none())
            .min_by_key(|&(_, edge)| {
                edge.vertices
                    .map(|v| state.available[v] - state.chosen[v])
                    .into_iter()
                    .min()
            })
            .map(|(id, _)| id);
        let Some(id) = id else {
            return Some(state);
        };
        for select in [true, false] {
            let mut next = state.clone();
            if self.propagate(&mut next, vec![(id, select)]) {
                if let Some(solved) = self.search(next) {
                    return Some(solved);
                }
            }
        }
        None
    }
}

#[derive(Clone)]
struct Components {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl Components {
    fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
            size: vec![1; count],
        }
    }

    fn root(&self, mut item: usize) -> usize {
        while self.parent[item] != item {
            item = self.parent[item];
        }
        item
    }

    fn join(&mut self, a: usize, b: usize) {
        let (mut a, mut b) = (self.root(a), self.root(b));
        if a != b {
            if self.size[a] < self.size[b] {
                std::mem::swap(&mut a, &mut b);
            }
            self.parent[b] = a;
            self.size[a] += self.size[b];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_DATA_1: &str = "...#..
......
F...F.
L..7..
......
...#..";

    const TEST_DATA_2: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn test_part_1_partial_board() {
        assert_eq!(solve_part1(TEST_DATA_1), "290521");
    }

    #[test]
    fn test_part_1_complete_board() {
        assert_eq!(solve_part1("F-7\n|#|\nL-J"), "50104");
    }

    #[test]
    fn test_part_1_larger_board() {
        assert_eq!(solve_part1(TEST_DATA_2), "1853455");
    }

    #[test]
    fn test_part_2_partial_board() {
        assert_eq!(solve_part2(TEST_DATA_1), "662985");
    }

    #[test]
    fn test_part_2_larger_board() {
        assert_eq!(solve_part2(TEST_DATA_2), "2663193");
    }
}

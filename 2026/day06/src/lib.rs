pub static TARGET_NODE_ID: usize = 2026;
pub static ANCHORS: [(usize, Point); 3] = [
    (1, Point { x: 47, y: 30 }),
    (2, Point { x: 29, y: 59 }),
    (3, Point { x: 56, y: 35 }),
];

pub static TEST_TARGET_NODE_ID: usize = 7;
pub static TEST_ANCHORS: [(usize, Point); 3] = [
    (1, Point { x: 11, y: 20 }),
    (2, Point { x: 10, y: 22 }),
    (3, Point { x: 12, y: 20 }),
];

#[derive(Eq, PartialEq, Debug)]
pub struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn rotate_90deg(&mut self) {
        let new_x = self.y;
        self.y = -self.x;
        self.x = new_x;
    }

    fn flip_x(&mut self) {
        self.y = -self.y;
    }

    fn flip_y(&mut self) {
        self.x = -self.x;
    }
}

#[derive(Debug)]
struct Node {
    id: usize,
    neighbour_list: [usize; 4],
    neighbour_count: usize,
}

impl Node {
    fn with_id(id: usize) -> Self {
        Node {
            id,
            neighbour_list: [0; 4],
            neighbour_count: 0,
        }
    }

    fn neighbours(&self) -> &[usize] {
        &self.neighbour_list[..self.neighbour_count]
    }

    fn has_neighbour(&self, id: usize) -> bool {
        self.neighbour_list.iter().find(|&&n| n == id).is_some()
    }

    fn add_neighbour(&mut self, id: usize) {
        if !self.has_neighbour(id) {
            assert!(self.neighbour_count < 4);
            self.neighbour_list[self.neighbour_count] = id;
            self.neighbour_count += 1;
        }
    }
}

pub struct Graph {
    nodes: Vec<Node>,
}

impl Graph {
    fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    fn add_edge(&mut self, a: usize, b: usize) {
        for i in self.nodes.len()..a.max(b) {
            self.nodes.push(Node::with_id(i + 1));
        }

        self.nodes[a - 1].add_neighbour(b);
        self.nodes[b - 1].add_neighbour(a);
    }

    fn node(&self, id: usize) -> &Node {
        &self.nodes[id - 1]
    }
}

pub struct Map {
    grid: Vec<usize>,
    width: usize,
    height: usize,
}

impl Map {
    fn new(width: usize, height: usize) -> Self {
        Self {
            grid: vec![0; width * height],
            width,
            height,
        }
    }

    fn set(&mut self, x: usize, y: usize, value: usize) {
        self.grid[x + self.width * y] = value;
    }

    fn get(&self, x: usize, y: usize) -> usize {
        self.grid[x + self.width * y]
    }

    fn find(&self, value: usize) -> Option<Point> {
        let (index, _) = self.grid.iter().enumerate().find(|(_, v)| **v == value)?;

        Some(Point {
            x: (index % self.width) as i64,
            y: (index / self.width) as i64,
        })
    }
}

pub fn parse(input: &str) -> Graph {
    let input_nodes = input.lines().map(|l| {
        let (id, neighbours) = l.split_once("-").unwrap();
        let id: usize = id.parse().unwrap_or_else(|_| panic!("can't parse {id}"));
        let neighbours: Vec<usize> = neighbours.split(",").map(|s| s.parse().unwrap()).collect();

        assert!(neighbours.len() <= 4);

        (id, neighbours)
    });

    let mut graph = Graph::new();

    for (id, neighbours) in input_nodes {
        for neighbour in neighbours {
            graph.add_edge(id, neighbour);
        }
    }

    graph
}

fn find_edge(graph: &Graph, start_id: usize, next_id: usize) -> Vec<usize> {
    let mut edge: Vec<usize> = vec![start_id, next_id];

    loop {
        let current_id = edge[edge.len() - 1];
        let last_id = edge[edge.len() - 2];

        let next_id = graph
            .node(current_id)
            .neighbours()
            .iter()
            .find(|&&id| id != last_id && graph.node(id).neighbour_count < 4)
            .unwrap();

        edge.push(*next_id);

        if graph.node(*next_id).neighbour_count == 2 {
            break;
        }
    }

    edge
}

fn find_edges(graph: &Graph, corner_id: usize) -> (Vec<usize>, Vec<usize>) {
    let corner_node = graph.node(corner_id);
    assert!(corner_node.neighbour_count == 2);

    (
        find_edge(graph, corner_id, corner_node.neighbours()[0]),
        find_edge(graph, corner_id, corner_node.neighbours()[1]),
    )
}

pub fn build_map(graph: &Graph) -> Map {
    let corners: Vec<&Node> = graph
        .nodes
        .iter()
        .filter(|node| node.neighbour_count == 2)
        .collect();

    let (edge1, edge2) = find_edges(graph, corners[0].id);

    let mut map = Map::new(edge1.len(), edge2.len());

    for (x, &node_id) in edge1.iter().enumerate() {
        map.set(x, 0, node_id);
    }

    for (y, &node_id) in edge2.iter().enumerate() {
        map.set(0, y, node_id);
    }

    for y in 1..map.height {
        for x in 1..map.width {
            let top_id = map.get(x, y - 1);
            let left_id = map.get(x - 1, y);
            let top_left_id = map.get(x - 1, y - 1);

            assert_ne!(top_id, 0);
            assert_ne!(left_id, 0);
            assert_ne!(top_left_id, 0);

            let top = graph.node(top_id);
            let left = graph.node(left_id);

            let node_ids: Vec<usize> = top
                .neighbours()
                .iter()
                .copied()
                .filter(|&node_id| {
                    node_id != top_left_id
                        && left
                            .neighbours()
                            .iter()
                            .find(|&node_id2| *node_id2 == node_id)
                            .is_some()
                })
                .collect();

            assert_eq!(node_ids.len(), 1);

            map.set(x, y, node_ids[0]);
        }
    }

    map
}

pub fn part1(input: &str) -> usize {
    let graph = parse(input);
    let map = build_map(&graph);

    map.get(map.width / 2, map.height / 2)
}

pub fn part2(input: &str, anchors: &[(usize, Point); 3], target_node_id: usize) -> String {
    let graph = parse(input);
    let map = build_map(&graph);

    let a = &anchors[0].1;
    let b = &anchors[1].1;
    let c = &anchors[2].1;

    let mut a_b = Point {
        x: b.x - a.x,
        y: b.y - a.y,
    };
    let mut a_c = Point {
        x: c.x - a.x,
        y: c.y - a.y,
    };

    let actual_a = map.find(anchors[0].0).unwrap();
    let actual_b = map.find(anchors[1].0).unwrap();
    let actual_c = map.find(anchors[2].0).unwrap();

    let test_a_b = Point {
        x: actual_b.x - actual_a.x,
        y: actual_b.y - actual_a.y,
    };
    let test_a_c = Point {
        x: actual_c.x - actual_a.x,
        y: actual_c.y - actual_a.y,
    };

    let target = map.find(target_node_id).unwrap();

    let mut offest_to_target = Point {
        x: target.x - actual_a.x,
        y: target.y - actual_a.y,
    };

    let mut found = false;

    'outer: for _ in 0..4 {
        for _ in 0..2 {
            if a_b == test_a_b && a_c == test_a_c {
                found = true;
                break 'outer;
            }

            a_b.flip_y();
            a_c.flip_y();
            offest_to_target.flip_y();

            if a_b == test_a_b && a_c == test_a_c {
                found = true;
                break 'outer;
            }

            a_b.flip_x();
            a_c.flip_x();
            offest_to_target.flip_x();
        }

        a_b.rotate_90deg();
        a_c.rotate_90deg();
        offest_to_target.rotate_90deg();
    }

    assert!(found);

    format!("{},{}", a.x + offest_to_target.x, a.y + offest_to_target.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    static TEST_INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_part1_example() {
        let part1_result = part1(TEST_INPUT);

        assert_eq!(part1_result, 6);
    }

    #[test]
    fn test_part2_example() {
        let part2_result = part2(TEST_INPUT, &TEST_ANCHORS, TEST_TARGET_NODE_ID);

        assert_eq!(part2_result, "12,22");
    }
}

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

            let node_ids: Vec<usize> = top.neighbours()
                .iter()
                .copied()
                .filter(|&node_id| {
                    node_id != top_left_id && left.neighbours().iter().find(|&node_id2| *node_id2 == node_id).is_some()
                }
            ).collect();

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

pub fn part2(input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        let part1_result = part1(input);

        assert_eq!(part1_result, 6);
    }

    #[test]
    fn test_part2_example() {
        let input = "";
        let part2_result = part2(input);

        assert_eq!(part2_result, 0);
    }
}

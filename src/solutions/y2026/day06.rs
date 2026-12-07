use std::collections::{HashMap, VecDeque};

type Node = usize;
type Coord = (i64, i64);

#[derive(Default)]
struct Graph {
    adjacency: HashMap<Node, Vec<Node>>,
}

impl Graph {
    fn add_edge(&mut self, a: Node, b: Node) {
        self.adjacency.entry(a).or_default().push(b);
        self.adjacency.entry(b).or_default().push(a);
    }

    fn distances(&self, start: Node) -> HashMap<Node, usize> {
        let mut distance = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);
        while let Some(node) = queue.pop_front() {
            let d = distance[&node];

            for &next in &self.adjacency[&node] {
                if !distance.contains_key(&next) {
                    distance.insert(next, d + 1);
                    queue.push_back(next);
                }
            }
        }

        distance
    }

    fn eccentricity(&self, start: Node) -> Option<usize> {
        let d = self.distances(start);
        (d.len() == self.adjacency.len()).then(|| *d.values().max().unwrap())
    }

    fn center(&self) -> Option<Node> {
        self.adjacency
            .keys()
            .filter_map(|&node| self.eccentricity(node).map(|ecc| (ecc, node)))
            .min()
            .map(|(_, node)| node)
    }

    fn canonical_coords(&self) -> HashMap<Node, Coord> {
        let mut corners: Vec<Node> = self
            .adjacency
            .iter()
            .filter(|(_, n)| n.len() == 2)
            .map(|(&k, _)| k)
            .collect();
        corners.sort();

        let c = corners[0];
        let dc = self.distances(c);
        let far = *corners.iter().max_by_key(|&&k| dc[&k]).unwrap();
        let a = *corners.iter().find(|&&k| k != c && k != far).unwrap();
        let da = self.distances(a);
        let side = dc[&a] as i64;

        self.adjacency
            .keys()
            .map(|&v| {
                let (dcv, dav) = (dc[&v] as i64, da[&v] as i64);
                let x = (dcv - dav + side) / 2;
                (v, (x, dcv - x))
            })
            .collect()
    }

    fn locate(&self, anchors: &[(Node, Coord)], target: Node) -> Option<Coord> {
        let canon = self.canonical_coords();
        let orient = |k: u8, (x, y): Coord| match k {
            0 => (x, y),
            1 => (-y, x),
            2 => (-x, -y),
            3 => (y, -x),
            4 => (-x, y),
            5 => (y, x),
            6 => (x, -y),
            _ => (-y, -x),
        };

        (0..8).find_map(|k| {
            let (n0, (gx, gy)) = anchors[0];
            let (ox, oy) = orient(k, canon[&n0]);
            let (tx, ty) = (gx - ox, gy - oy);
            anchors
                .iter()
                .all(|&(n, (ax, ay))| {
                    let (px, py) = orient(k, canon[&n]);
                    (px + tx, py + ty) == (ax, ay)
                })
                .then(|| {
                    let (px, py) = orient(k, canon[&target]);
                    (px + tx, py + ty)
                })
        })
    }
}

fn make_graph(input: &str) -> Graph {
    let mut graph = Graph::default();
    for line in input.trim().lines() {
        let (from, to) = line.split_once("-").unwrap();
        let from: Node = from.trim().parse().unwrap();
        for i in to.split(",") {
            graph.add_edge(from, i.trim().parse().unwrap());
        }
    }
    graph
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let graph = make_graph(input);
    graph.center().unwrap()
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let graph = make_graph(input);
    let (x, y) = graph
        .locate(&[(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)
        .unwrap();
    format!("{x},{y}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE).to_string(), "6");
    }

    #[test]
    #[ignore = "fill in EXAMPLE and expected answer"]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE).to_string(), "12,22");
    }
}

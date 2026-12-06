use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;

type ID = i32;
type CnxMap = HashMap<ID, Vec<ID>>;

/// Parse text into connections and corner IDs.
fn parse(input: &str) -> CnxMap {
    let mut map = HashMap::new();

    for l in input.lines() {
        let (ax, bxs) = l.split_once("-").unwrap();
        let a: i32 = ax.parse().unwrap();
        for bx in bxs.split(",") {
            let b: i32 = bx.parse().unwrap();
            map.entry(a).or_insert(vec![]).push(b);
            map.entry(b).or_insert(vec![]).push(a);
        }
    }
    map
}
fn find_center(map: &CnxMap) -> ID {
    let mut frontier = vec![];
    let mut seen: HashSet<ID> = HashSet::new();
    for (a, bs) in map.iter() {
        if bs.len() == 2 {
            frontier.push(a);
            seen.insert(*a);
        }
    }
    println!("Corners are: {frontier:?}");
    while frontier.len() > 0 {
        let mut new_frontier = vec![];
        for a in frontier {
            for b in &map[a] {
                if seen.insert(*b) {
                    new_frontier.push(b);
                }
            }
        }
        if new_frontier.len() == 1 {
            return *new_frontier[0];
        }
        frontier = new_frontier;
    }
    panic!("Empty frontier remain... no center..?");
}

type Coord = (i32, i32);
type CoordMap = HashMap<ID, Coord>;

/// All coords in a certain Manhattan distance from the center.
fn diamond(center: &Coord, dist: &i32) -> HashSet<Coord> {
    let (x0, y0) = center;
    let mut coords = HashSet::new();
    for (dx, dy) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
        for i in 0..=*dist {
            coords.insert((x0 + dx * i, y0 + dy * (dist - i)));
        }
    }
    // println!("{center:?}+{dist:?} = {coords:?}");
    coords
}

fn get_coord(map: &CnxMap, coords: &CoordMap, at: ID) {
    let mut dists: HashMap<ID, i32> = HashMap::new();
    dists.insert(at, 0);
    let mut frontier = vec![at];
    while frontier.len() > 0 {
        let mut new_frontier = vec![];
        for a in frontier {
            for b in &map[&a] {
                if !dists.contains_key(&b) {
                    dists.insert(*b, dists.get(&a).unwrap() + 1);
                    new_frontier.push(*b);
                }
            }
        }
        frontier = new_frontier;
    }

    let mut possible: HashSet<Coord> = HashSet::new();
    for (id, coord) in coords.iter() {
        let dist = dists.get(&id).unwrap();
        let dia = diamond(&coord, &dist);
        if possible.len() == 0 {
            possible = dia
        } else {
            possible = possible.intersection(&dia).cloned().collect();
        }
        println!("Point {id} at {coord:?} is distance {dist}");
    }
    println!("PART 2: Possible coords are {possible:?}");
}

const FP: &str = "06.txt";
fn main() {
    let input = read_to_string(FP).expect("unknown path");
    let map = parse(&input);
    let center = find_center(&map);
    println!("PART 1: Center is {center}");

    let mut coords: CoordMap = HashMap::new();
    coords.insert(1, (47, 30));
    coords.insert(2, (29, 59));
    coords.insert(3, (56, 35));
    // coords.insert(1, (11, 20));
    // coords.insert(2, (10, 22));
    // coords.insert(3, (12, 20));

    let desired: ID = 2026;
    get_coord(&map, &coords, desired);
}

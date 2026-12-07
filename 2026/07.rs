#![allow(unused)]

use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;
use std::hash::Hash;
use std::str::FromStr;

type LocName = String;
type Map = HashMap<LocName, Location>;

#[derive(Clone, Debug)]
enum Location {
    // As provided...
    Coord(i32, i32),
    Offset(LocName, i32, i32),
    Between(LocName, LocName),
}

// MARK: Location parsing

#[derive(Debug, PartialEq, Eq)]
struct LocationParseError;

impl FromStr for Location {
    type Err = LocationParseError;
    fn from_str(string: &str) -> Result<Self, Self::Err> {
        if let Some(inst) = string.strip_prefix("between ") {
            let (a, b) = inst.split_once(" and ").unwrap();
            Ok(Self::Between((&a).to_string(), (&b).to_string()))
        } else if let Some(inst) = string.strip_prefix("at ") {
            let (x, y) = inst.split_once(",").unwrap();
            Ok(Self::Coord(x.parse().unwrap(), y.parse().unwrap()))
        } else {
            let (offset, from) = string.split_once(" from ").unwrap();
            let (dx, dy) = offset.split_once(",").unwrap();
            Ok(Self::Offset(
                (&from).to_string(),
                dx.trim_prefix("+").parse().unwrap(),
                dy.trim_prefix("+").parse().unwrap(),
            ))
        }
    }
}
/// Find a map from an input string.
fn parse(input: &str) -> Map {
    let mut map = HashMap::new();
    for l in input.lines() {
        let (loc, sinst) = l.split_once(" is ").unwrap();
        let inst = Location::from_str(sinst).unwrap();
        map.insert(loc.to_string(), inst);
    }
    map
}

// MARK: Part 1 (direct find)

fn find(map: &Map, coords: &mut HashMap<LocName, (i32, i32)>, id: LocName) -> (i32, i32) {
    if coords.contains_key(&id) {
        return *coords.get(&id).unwrap();
    }
    let coord = match map.get(&id).unwrap() {
        Location::Coord(x, y) => (*x, *y),
        Location::Between(a, b) => {
            let (ax, ay) = find(&map, coords, a.to_string());
            let (bx, by) = find(&map, coords, b.to_string());
            ((ax + bx) / 2, (ay + by) / 2)
        }
        Location::Offset(from, dx, dy) => {
            let (ax, ay) = find(&map, coords, from.to_string());
            (ax + dx, ay + dy)
        }
    };
    coords.insert(id, coord);
    coord
}

// MARK: main()

const FP: &str = "07.txt";
fn main() {
    let input = read_to_string(FP).expect("unknown path");
    let map = parse(&input);

    let mut coords = HashMap::new();
    let shovel = find(&map, &mut coords, "SHOVEL".to_string());
    println!("PART 1: got {shovel:?}");
}

use std::collections::HashSet;
use std::fs::read_to_string;

const FP: &str = "03.txt";
type Coord = (i32, i32);

fn pairs<T>(items: Vec<&T>) -> Vec<(&T, &T)> {
    let mut pairs: Vec<(&T, &T)> = Vec::new();
    for i in 0..items.len() {
        for j in (i + 1)..items.len() {
            pairs.push((&items[i], &items[j]));
        }
    }
    pairs
}

fn main() {
    let input = read_to_string(FP).expect("unknown path");
    let mut coords: HashSet<Coord> = HashSet::new();

    let mut cartesian_squares = 0;

    for (yu, line) in input.lines().enumerate() {
        let y = yu as i32;
        let mut x_corners: HashSet<i32> = HashSet::new();
        for (xu, char) in line.chars().enumerate() {
            let x = xu as i32;
            if char == '#' {
                for &x0 in &x_corners {
                    let size = x - x0;
                    let tl = coords.get(&(y - size, x));
                    let tr = coords.get(&(y - size, x0));
                    if tl.is_some() && tr.is_some() {
                        cartesian_squares += 1;
                    }
                }
                x_corners.insert(x);
                coords.insert((y, x));
            }
        }
    }
    println!("PART 1: Cartesian squares: {cartesian_squares}");

    let mut all_squares = 0;
    let mut coord_vec: Vec<_> = coords.iter().collect();
    coord_vec.sort();
    for ((y0, x0), (y1, x1)) in pairs(coord_vec) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        if dx <= 0 || dy < 0 {
            continue;
        }
        // With some rotation, we have corners:
        // 0  1
        //
        // 2  3
        let c2 = (y0 + dx, x0 - dy);
        let c3 = (y1 + dx, x1 - dy);
        // println!("({y0},{x0}), ({y1},{x1}): {dy},{dx} => {c2:?} {c3:?}");

        if coords.contains(&c2) && coords.contains(&c3) {
            // println!("Yea!");
            all_squares += 1;
        }
    }
    println!("PART 2: All squares: {all_squares}");
}

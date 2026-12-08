use std::collections::HashSet;
use std::ops::Sub;
use std::sync::OnceLock;
use std::{fmt, fs, io};

/// An (integer) coordinate on a 2d grid

#[derive(Clone, Copy, Eq, PartialEq, Hash, PartialOrd, Ord)]
struct Coordinate {
    x: usize,
    y: usize,
}

impl fmt::Display for Coordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Coord({}, {})", self.x, self.y)
    }
}

impl Coordinate {
    fn as_point(&self) -> Point {
        Point {
            x: self.x as f32,
            y: self.y as f32,
        }
    }
}

/// A (floating) 2-d vector point on an euclidian plane
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(x={},y={})", self.x, self.y)
    }
}

impl Point {
    fn rotate(&self, angle: &f32) -> Point {
        let radians = angle.to_radians();

        let xr = self.x * radians.cos() - self.y * radians.sin();
        let yr = self.x * radians.sin() + self.y * radians.cos();

        Point { x: xr, y: yr }
    }

    fn subtract(&self, v: &Point) -> Point {
        Point {
            x: self.x - v.x,
            y: self.y - v.y,
        }
    }

    fn translate(&self, v: &Point) -> Point {
        Point {
            x: self.x + v.x,
            y: self.y + v.y,
        }
    }

    fn round(&self) -> Point {
        Point {
            x: self.x.round(),
            y: self.y.round(),
        }
    }

    fn magnitude(&self) -> f32 {
        self.abs().sum()
    }

    fn abs(&self) -> Point {
        Point {
            x: self.x.abs(),
            y: self.y.abs(),
        }
    }

    fn sum(&self) -> f32 {
        self.x + self.y
    }

    fn as_coord(&self) -> Coordinate {
        Coordinate {
            x: self.x.round() as usize,
            y: self.y.round() as usize,
        }
    }
}

// A Square

struct Square {
    // top-left point
    x: usize,
    y: usize,

    // length of both sides
    size: f32,

    // rotation in degrees between 0 and 89
    degree: f32,

    // compute corners only once
    first_corner: OnceLock<Point>,
    second_corner: OnceLock<Point>,
    third_corner: OnceLock<Point>,
    fourth_corner: OnceLock<Point>,
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let array = self.distances();

        write!(
            f,
            "Square(x={}, y={}, size={}, degree={})
\tc1={}
\tc2={}
\tc3={}
\tc4={}
\tc1c2={} mag={}
\tc2c3={} mag={}
\tc3c4={} mag={}
\tc4c1={} mag={}
\tc1c3={} mag={}
\tc2c4={} mag={}
\tvalid={}",
            self.x,
            self.y,
            self.size,
            self.degree,
            self.first_corner().as_coord(),
            self.second_corner().as_coord(),
            self.third_corner().as_coord(),
            self.fourth_corner().as_coord(),
            array[0],
            array[0].magnitude(),
            array[1],
            array[1].magnitude(),
            array[2],
            array[2].magnitude(),
            array[3],
            array[3].magnitude(),
            array[4],
            array[4].magnitude(),
            array[5],
            array[5].magnitude(),
            self.valid(),
        )
    }
}

impl Square {
    fn new(x: usize, y: usize, size: f32, degree: f32) -> Self {
        Self {
            x: x,
            y: y,
            size: size,
            degree: degree,
            first_corner: OnceLock::new(),
            second_corner: OnceLock::new(),
            third_corner: OnceLock::new(),
            fourth_corner: OnceLock::new(),
        }
    }

    fn first_corner(&self) -> Point {
        *self.first_corner.get_or_init(|| {
            Coordinate {
                x: self.x,
                y: self.y,
            }
            .as_point()
            .round()
        })
    }

    fn second_corner(&self) -> Point {
        *self.second_corner.get_or_init(|| {
            let prev = self.first_corner();
            let tr = Point {
                x: self.size,
                y: 0.,
            };
            let trr = tr.rotate(&self.degree);
            let next = prev.translate(&trr);

            // eprintln!(
            //     "2th: tr={} degree={} rot={} next={} coord={}",
            //     tr,
            //     self.degree,
            //     trr,
            //     next,
            //     next.round()
            // );

            next.round()
        })
    }

    fn third_corner(&self) -> Point {
        *self.third_corner.get_or_init(|| {
            let prev = self.second_corner();
            let tr = Point {
                x: 0.,
                y: self.size,
            };
            let trr = tr.rotate(&self.degree);
            let next = prev.translate(&trr);

            // eprintln!(
            //     "3th: tr={} degree={} rot={} next={} coord={}",
            //     tr,
            //     self.degree,
            //     trr,
            //     next,
            //     next.round()
            // );

            next.round()
        })
    }

    fn fourth_corner(&self) -> Point {
        *self.fourth_corner.get_or_init(|| {
            let prev = self.third_corner();
            let tr = Point {
                x: -self.size,
                y: 0.,
            };
            let trr = tr.rotate(&self.degree);
            let next = prev.translate(&trr);

            // eprintln!(
            //     "4th: tr={} degree={} rot={} next={} coord={}",
            //     tr,
            //     self.degree,
            //     trr,
            //     next,
            //     next.round()
            // );

            next.round()
        })
    }

    fn distances(&self) -> [Point; 6] {
        let c1 = self.first_corner();
        let c2 = self.second_corner();
        let c3 = self.third_corner();
        let c4 = self.fourth_corner();

        // sides
        let c1c2 = c2.subtract(&c1);
        let c2c3 = c3.subtract(&c2);
        let c3c4 = c4.subtract(&c3);
        let c4c1 = c1.subtract(&c4);

        // diagonals
        let c1c3 = c3.subtract(&c1);
        let c2c4 = c4.subtract(&c2);

        [c1c2, c2c3, c3c4, c4c1, c1c3, c2c4]
    }

    fn corners(&self) -> HashSet<Coordinate> {
        HashSet::from([
            self.first_corner().as_coord(),
            self.second_corner().as_coord(),
            self.third_corner().as_coord(),
            self.fourth_corner().as_coord(),
        ])
    }

    fn valid(&self) -> bool {
        let c1 = self.first_corner();
        let c2 = self.second_corner();
        let c3 = self.third_corner();
        let c4 = self.fourth_corner();

        // valid only if first corner is left-most and upper-most
        for other in [c2, c3, c4] {
            if other.x <= c1.x && other.y <= c1.y {
                // println!(
                //     "invalid: first={} other={} with {} <= {} and {} <= {}",
                //     c1, other, other.x, c1.x, other.y, c1.y
                // );
                return false;
            }
        }

        // valid only if all points are non-negative
        for c in [c1, c2, c3, c4] {
            if c.x < 0. || c.y < 0. {
                return false;
            }
        }

        // valid only valid if all points are unique
        if self.corners().len() != 4 {
            // println!("invalid: not unique");
            return false;
        }

        // valid only if all side distances are equal
        let [c1c2, c2c3, c3c4, c4c1, c1c3, c2c4] = self.distances();
        let sides = [c1c2, c2c3, c3c4, c4c1];

        if sides
            .windows(2)
            .any(|p| p[0].magnitude() != p[1].magnitude())
        {
            return false;
        }

        if c1c3.magnitude() != c2c4.magnitude() {
            return false;
        }

        // vlaid only if all diagonal distances are equal

        // otherwise valid
        true
    }
}

impl PartialEq for Square {
    fn eq(&self, other: &Self) -> bool {
        self.corners() == other.corners()
    }
}

impl Eq for Square {}

impl std::hash::Hash for Square {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.first_corner().as_coord().hash(state);
        self.second_corner().as_coord().hash(state);
        self.third_corner().as_coord().hash(state);
        self.fourth_corner().as_coord().hash(state);
    }
}

struct Forest {
    grid: Vec<Vec<bool>>,
}

impl Forest {
    fn from_string(s: &String) -> Self {
        let mut grid = Vec::new();

        for ln in s.lines() {
            grid.push(
                ln.chars()
                    .map(|c| match c {
                        '#' => true,
                        _ => false,
                    })
                    .collect(),
            );
        }

        Forest { grid: grid }
    }

    fn to_string(&self) -> String {
        let mut grid_as_str = String::new();

        for (idx, inner) in self.grid.iter().enumerate() {
            for c in inner.iter() {
                grid_as_str.push(match c {
                    true => '#',
                    false => '.',
                });
            }

            if idx < self.size() - 1 {
                grid_as_str.push('\n');
            }
        }

        grid_as_str.to_string()
    }

    fn size(&self) -> usize {
        self.grid.len()
    }

    fn num_trees(&self) -> usize {
        self.grid
            .iter()
            .flatten()
            .filter(|has_tree| **has_tree)
            .count()
    }

    fn has_tree(&self, c: &Coordinate) -> bool {
        match self.grid.get(c.x) {
            Some(inner_vec) => match inner_vec.get(c.y) {
                Some(has_tree) => *has_tree,
                None => false,
            },
            None => false,
        }
    }

    fn iter(&self) -> impl Iterator<Item = (Coordinate, bool)> {
        self.grid.iter().enumerate().flat_map(|(x, inner_vec)| {
            inner_vec
                .iter()
                .enumerate()
                .map(move |(y, has_tree)| (Coordinate { x: x, y: y }, *has_tree))
        })
    }

    fn iter_trees(&self) -> impl Iterator<Item = Coordinate> {
        self.iter()
            .filter(|(_, has_tree)| *has_tree)
            .map(|(coord, _)| coord)
    }

    fn square_has_trees(&self, square: &Square) -> bool {
        self.has_tree(&square.first_corner().as_coord())
            && self.has_tree(&square.second_corner().as_coord())
            && self.has_tree(&square.third_corner().as_coord())
            && self.has_tree(&square.fourth_corner().as_coord())
    }
}

impl fmt::Display for Forest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Forest(size={}x{} trees={})\n{}",
            self.size(),
            self.size(),
            self.num_trees(),
            self.to_string()
        )
    }
}

fn display_square(size: usize, sq: Square) -> String {
    let mut out_vec: Vec<Vec<char>> = Vec::new();

    for _ in 0..size {
        let mut row = Vec::new();
        for _ in 0..size {
            row.push('.');
        }
        out_vec.push(row);
    }

    for c in sq.corners() {
        println!("{c}");
        out_vec[c.y][c.x] = '#';
    }

    let mut out = String::new();
    for inner in out_vec.iter() {
        for c in inner.iter() {
            out.push(*c);
        }
        out.push('\n');
    }

    out
}

fn parse_arguments() -> (String, bool) {
    let mut input_path: Option<String> = None;
    let mut advanced: bool = false;

    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--advanced" | "-a" => advanced = true,
            _ => {
                if input_path.is_some() {
                    panic!("Unexpected argument: {arg}")
                }
                input_path = Some(arg)
            }
        }
    }

    (input_path.unwrap_or("input.txt".to_string()), advanced)
}

fn solve() -> io::Result<()> {
    let (input_path, advanced) = parse_arguments();
    println!("input={input_path} advanced={advanced}");

    let raw_map: String = fs::read_to_string(input_path)?;
    let allow_rotation = advanced;

    let forest = Forest::from_string(&raw_map);
    println!("{forest}");

    let mut square_set = HashSet::new();

    let max_degree;
    if allow_rotation {
        max_degree = 90;
    } else {
        max_degree = 1
    }

    let size_steps: Vec<f32> = (0..=forest.size() * 10).map(|x| x as f32 / 10.0).collect();
    let degree_steps: Vec<f32> = (0..=max_degree * 10).map(|x| x as f32 / 10.0).collect();

    println!("sizes: {:?}\ndegrees: {:?}", size_steps, degree_steps);

    for tree_coord in forest.iter_trees() {
        for size in size_steps.iter() {
            for degree in degree_steps.iter() {
                let square = Square::new(tree_coord.x, tree_coord.y, *size, *degree);

                if square.valid() && forest.square_has_trees(&square) {
                    square_set.insert(square);
                }
            }
        }
    }

    println!("squares={}", square_set.len());

    Ok(())
}

fn main() {
    match solve() {
        Ok(_) => {}
        Err(e) => {
            println!("{e}")
        }
    }
}

use std::{fs, io, process::exit};

enum Waypoint {
    RED,
    ORANGE,
    YELLOW,
    GREEN,
    BLUE,
    VIOLET,
}

impl Waypoint {
    fn from_char(value: &char) -> Option<Waypoint> {
        match value {
            'r' => Some(Self::RED),
            'o' => Some(Self::ORANGE),
            'y' => Some(Self::YELLOW),
            'g' => Some(Self::GREEN),
            'b' => Some(Self::BLUE),
            'v' => Some(Self::VIOLET),
            _ => None,
        }
    }

    fn as_idx(&self) -> usize {
        match self {
            Self::RED => 0,
            Self::ORANGE => 1,
            Self::YELLOW => 2,
            Self::GREEN => 3,
            Self::BLUE => 4,
            Self::VIOLET => 5,
        }
    }

    fn as_priority(&self) -> usize {
        match self {
            Self::RED => 5,
            Self::VIOLET => 4,
            Self::BLUE => 3,
            Self::GREEN => 2,
            Self::YELLOW => 1,
            Self::ORANGE => 0,
        }
    }

    fn distance(&self, to: &Waypoint) -> i32 {
        DISTANCE_MATRIX[self.as_idx()][to.as_idx()]
    }
}

//   r, o, y, g, b, v
const DISTANCE_MATRIX: [[i32; 6]; 6] = [
    [6, 1, 2, 3, 4, 5], // r
    [5, 6, 1, 2, 3, 4], // o
    [4, 5, 6, 1, 2, 3], // y
    [3, 4, 5, 6, 1, 2], // g
    [2, 3, 4, 5, 6, 1], // b
    [1, 2, 3, 4, 5, 6], // v
];

const APPLY_SORT: bool = true;

fn main() -> io::Result<()> {
    let raw_path = fs::read_to_string("input.txt")?;
    let path = raw_path.trim();

    let mut waypoints: Vec<Waypoint> = Vec::new();

    for c in path.chars() {
        match Waypoint::from_char(&c) {
            None => {
                println!("Path has invalic character {}", c);
                exit(1)
            }
            Some(v) => {
                waypoints.push(v);
            }
        }
    }

    if APPLY_SORT {
        waypoints.sort_by_key(|x| x.as_priority());
        waypoints.reverse();
    }

    let start_location = Waypoint::RED;
    let mut distance_travaled = 0;
    let mut current_location: &Waypoint = &start_location;

    for next_location in waypoints.iter() {
        distance_travaled += current_location.distance(next_location);
        current_location = next_location;
    }

    println!("distance: {}", distance_travaled);

    Ok(())
}

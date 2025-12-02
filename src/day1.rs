use std::{fs::File, io::Read};

pub fn solve() {
    println!("🎁 Day 1");

    let mut file = File::open("input/day1.txt").unwrap();
    let mut input = String::new();
    let _ = file.read_to_string(&mut input);

    let t = input.trim();

    let lines = t.lines();

    let mut safe = Safe::new();
    let mut zero_count = 0;
    let mut zeros_passed = 0;
    for line in lines {
        let rot = Rotations::parse(line);
        //println!(
        //    "Moving safe {:?} positions to the {:?}",
        //    rot.positions, rot.direction
        //);
        let num_zeros_passed = safe.rotate(rot);
        zeros_passed += num_zeros_passed;
        //println!("Safe is now at {:?}", safe.position);
        if safe.position == 0 {
            zero_count += 1;
        }
    }

    println!("Found {} combinations that stops safe to zero", zero_count);
    println!("Found {} times the safe passed zero", zeros_passed);
}

#[derive(Debug)]
enum Direction {
    L,
    R,
}

impl Direction {
    pub fn from_str(input: &str) -> Result<Direction, &'static str> {
        match input {
            "L" => Ok(Direction::L),
            "R" => Ok(Direction::R),
            _ => Err("Not a valid diraction of either, 'L' or 'R'"),
        }
    }
}

#[derive(Debug)]
struct Rotations {
    direction: Direction,
    positions: i32,
}

impl Rotations {
    pub fn parse(input: &str) -> Rotations {
        let dir = input.get(0..1).expect("char at first index");
        let pos = input.get(1..).expect("number on rest of line");
        let pos_int: i32 = pos.parse().expect("to be a number");

        let direction = Direction::from_str(dir).expect("to be a valid direction");

        Rotations {
            direction,
            positions: pos_int,
        }
    }
}

#[derive(Debug)]
struct Safe {
    pub position: i32,
    max_position: i32,
}

impl Safe {
    pub fn new() -> Safe {
        Safe {
            position: 50,
            max_position: 99,
        }
    }

    pub fn rotate(&mut self, rot: Rotations) -> i32 {
        let mut num_times_passed_zero = 0;
        match rot.direction {
            Direction::L => {
                let start_pos = self.position;
                self.position -= rot.positions;
                while self.position < 0 {
                    self.position = self.max_position + self.position + 1;
                    if start_pos == 0 && self.position > 0 {
                        continue;
                    }
                    num_times_passed_zero += 1;
                }
                if self.position == 0 {
                    num_times_passed_zero += 1;
                }
            }
            Direction::R => {
                self.position += rot.positions;
                while self.position > self.max_position {
                    self.position = self.position - self.max_position - 1;
                    num_times_passed_zero += 1;
                }
            }
        }
        num_times_passed_zero
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve_input() {
        let inp = r#"
L68
L30
R48
L5
R60
L55
L1
L99
R14
L82
"#;
        solve(inp);
    }
}

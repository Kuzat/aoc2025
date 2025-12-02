use std::{fs::File, io::Read};

pub fn solve() {
    println!("🎄 Day 2");

    let mut file = File::open("input/day2.txt").unwrap();
    let mut input = String::new();
    let _ = file.read_to_string(&mut input);

    let mut invalid_ids: Vec<ID> = Vec::new();
    let ranges = input.rsplit(',');
    for range in ranges {
        let id_range = IDRange::new(range);
        invalid_ids.extend(id_range.find_invalid_ids());
    }

    //dbg!(&invalid_ids);

    let sum_invalid = invalid_ids
        .iter()
        .map(|id| id.id_num)
        .reduce(|acc, id| acc + id)
        .unwrap();

    println!("Sum of all invalid ids: {}", sum_invalid);
    ()
}

#[derive(Debug)]
struct ID {
    id: String,
    id_num: i64,
}

impl ID {
    pub fn new(id: &str) -> ID {
        let id_num: i64 = id.parse().unwrap();
        ID {
            id: id.to_string(),
            id_num,
        }
    }

    pub fn _is_invalid_part1(&self) -> bool {
        // split in two and compare
        let mut num1 = self.id.clone();
        let num2 = num1.split_off(self.id.len() / 2);

        num1 == num2
    }

    fn is_invalid_part2(&self) -> bool {
        let chars: Vec<_> = self.id.chars().collect();
        let chars_len = chars.len();

        let mut w = 1;

        while w <= chars_len / 2 {
            // Reset vals
            let mut t = 1;
            let mut is_same = true;
            while w * t + w <= chars_len && is_same {
                if chars[0..w] == chars[t * w..t * w + w] {
                    is_same = true;
                } else {
                    is_same = false;
                }
                t += 1;
            }
            if is_same && w * (t - 1) + w == chars_len {
                return true;
            }
            w += 1;
        }

        false
    }

    fn to(&self, to_id: &ID) -> impl Iterator<Item = ID> {
        let from = self.id_num;
        let to = to_id.id_num + 1; // inclusive

        (from..to)
            .map(|id| ID {
                id_num: id,
                id: id.to_string(),
            })
            .into_iter()
    }
}

#[derive(Debug)]
struct IDRange {
    start: ID,
    end: ID,
}

impl IDRange {
    pub fn new(range: &str) -> IDRange {
        // it is formatted as 'num-num'
        let (start, end) = range.trim().split_once("-").unwrap();

        IDRange {
            start: ID::new(start),
            end: ID::new(end),
        }
    }

    pub fn find_invalid_ids(&self) -> Vec<ID> {
        // Generate IDs in range
        self.start
            .to(&self.end)
            .filter(|id| id.is_invalid_part2())
            .collect()
    }
}

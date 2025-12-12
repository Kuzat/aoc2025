use std::{fs::File, io::Read};

pub fn solve() {
    println!("🗻 Day 6");

    let mut unparsed_problems: Vec<Vec<&str>> = Vec::new();

    let mut file = File::open("input/day6.txt").unwrap();
    let mut input = String::new();
    let _ = file.read_to_string(&mut input);

    for line in input.trim().lines() {
        let items: Vec<_> = line.trim().split_whitespace().collect();

        for i in 0..items.len() {
            if unparsed_problems.get(i).is_none() {
                unparsed_problems.push(vec![items[i]]);
            } else {
                unparsed_problems[i].push(items[i]);
            }
        }
    }

    let problems: Vec<CephaMethProblem> = unparsed_problems
        .iter()
        .map(|prob| CephaMethProblem::new(prob))
        .collect();

    //dbg!(&problems);

    let mut total_solved = 0;
    for problem in &problems {
        total_solved += problem.solve();
    }

    println!("Grand total of all probelms {}", total_solved);

    ()
}

#[derive(Debug)]
enum OperationSymbol {
    Add,
    Mult,
}

impl OperationSymbol {
    fn new(op: &str) -> Result<OperationSymbol, String> {
        match op {
            "+" => Ok(Self::Add),
            "*" => Ok(Self::Mult),
            _ => Err("Not a valid operation ".to_string() + op),
        }
    }
}

#[derive(Debug)]
struct CephaMethProblem {
    numbers: Vec<i64>,
    operation: OperationSymbol,
}

impl CephaMethProblem {
    fn new(items: &Vec<&str>) -> CephaMethProblem {
        let mut nums: Vec<i64> = Vec::new();
        let op = items.last().unwrap().trim();

        for item in &items[..items.len() - 1] {
            let item = item.trim();

            // Try parse to number if not number then it should be the operation symbol
            let num: i64 = item.parse().unwrap();
            nums.push(num);
        }

        CephaMethProblem {
            numbers: nums,
            operation: OperationSymbol::new(op).expect("Should be a valid math symbol"),
        }
    }

    fn solve(&self) -> i64 {
        match self.operation {
            OperationSymbol::Add => self.solve_add(),
            OperationSymbol::Mult => self.solve_mult(),
        }
    }

    fn solve_add(&self) -> i64 {
        let mut total = 0;
        for num in &self.numbers {
            total += num;
        }
        total
    }

    fn solve_mult(&self) -> i64 {
        let mut total = 1;
        for num in &self.numbers {
            total = total * num;
        }
        total
    }
}

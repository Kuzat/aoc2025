use std::{fs::File, io::Read};

pub fn solve() {
    println!("⛄ Day 3");

    let mut file = File::open("input/day3.txt").unwrap();
    let mut input = String::new();
    let _ = file.read_to_string(&mut input);

    let mut total_joltage: u64 = 0;
    for line in input.lines() {
        let bank = Bank::new(line).expect("bank battery labels to be digits");
        let joltage = bank.find_largest_joltage(12);
        total_joltage += joltage
    }

    println!("Total joltage: {}", total_joltage);
}

#[derive(Debug)]
struct Bank {
    batteries: Vec<char>,
    batteries_digit: Vec<u32>,
}

impl Bank {
    fn new(input: &str) -> Result<Bank, String> {
        let chars = input.trim().chars();

        let mut digits = Vec::new();
        // Validate they can all be parsed to numbers
        for char in chars.clone() {
            match char.to_digit(10) {
                None => return Err("Could not parse digit label for battery".to_string()),
                Some(digit) => {
                    digits.push(digit);
                }
            }
        }

        Ok(Bank {
            batteries: chars.collect(),
            batteries_digit: digits,
        })
    }

    fn _find_largest_joltage_two(&self) -> u32 {
        let mut largest = 0;

        for (idx, i) in self.batteries.clone().iter().enumerate() {
            for j in &self.batteries.clone()[idx + 1..] {
                let ij = i.to_string() + &j.to_string();
                let num: u32 = ij.parse().unwrap();
                if num > largest {
                    largest = num
                }
            }
        }

        largest
    }

    fn find_largest_joltage(&self, num_batteries: usize) -> u64 {
        let mut indexes: Vec<usize> = Vec::new();

        for i in 0..num_batteries {
            // Find the 'i'th largest digit make sure that there is num_batteries-i digits after it
            let mut largest: u32 = 0;
            let last_digit_index: usize = match indexes.last() {
                None => 0,
                Some(last) => last + 1,
            };
            let mut idx = last_digit_index;
            let mut largest_idx = last_digit_index;
            for digit in &self.batteries_digit
                [last_digit_index..self.batteries_digit.len() - (num_batteries - i - 1)]
            {
                if *digit > largest {
                    //dbg!(*digit);
                    //dbg!(largest);
                    //dbg!(idx);
                    largest = *digit;
                    largest_idx = idx
                }
                idx += 1;
            }
            indexes.push(largest_idx);
        }

        let mut joltage: String = String::new();
        for idx in indexes {
            joltage.push(self.batteries[idx].clone());
        }

        joltage.parse().unwrap()
    }
}

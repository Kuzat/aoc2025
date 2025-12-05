use std::{fs::File, io::Read, usize};

pub fn solve() {
    println!("🌨️ Day 5");

    let mut file = File::open("input/day5.txt").unwrap();
    let mut input = String::new();
    let _ = file.read_to_string(&mut input);

    let (range_str, ingredients_str) = input.split_once("\n\n").unwrap();

    let fresh_range = FreshIngredients::new(range_str);
    dbg!(&fresh_range);

    let mut fresh_ingredients = 0;
    for ingredient_str in ingredients_str.trim().lines() {
        let ingredient: usize = ingredient_str.parse().unwrap();
        if fresh_range.is_fresh(ingredient) {
            println!("Ingredient {} is fresh", ingredient);
            fresh_ingredients += 1;
        }
    }

    println!("There are {} fresh ingredients", fresh_ingredients);

    let fresh_ids = fresh_range.fresh_ids();

    println!(
        "{} number of ingredient IDs are considered fresh",
        fresh_ids
    );
}

#[derive(Debug, Clone)]
struct FreshIngredientRange {
    start: usize,
    stop: usize,
}

impl FreshIngredientRange {
    fn new(start: usize, stop: usize) -> FreshIngredientRange {
        FreshIngredientRange {
            start: start,
            stop: stop,
        }
    }

    fn is_fresh(&self, ingredient: usize) -> bool {
        ingredient >= self.start && ingredient <= self.stop
    }

    fn fresh_ids(&self) -> usize {
        self.stop + 1 - self.start
    }

    /// Check if the other is overlapping with self
    fn is_overlapping(&self, other: &FreshIngredientRange) -> bool {
        if self.start <= other.start {
            if self.stop < other.start {
                return false;
            }
        }

        if self.start > other.stop {
            return false;
        }

        return true;
    }

    fn update_intersect(&mut self, other: &FreshIngredientRange) {
        if other.start < self.start {
            self.start = other.start;
        }

        if other.stop > self.stop {
            self.stop = other.stop;
        }
    }
}

#[derive(Debug)]
struct FreshIngredients {
    ranges: Vec<FreshIngredientRange>,
}

impl FreshIngredients {
    fn new(input: &str) -> FreshIngredients {
        // Should be a string of ids as 'start-stop' of inclusive ids
        // separated by newline. They can overlap.
        let mut ranges: Vec<FreshIngredientRange> = Vec::new();

        for line in input.trim().lines() {
            let (start_str, stop_str) = line.split_once('-').unwrap();

            let start: usize = start_str.parse().unwrap();
            let stop: usize = stop_str.parse().unwrap();

            let fresh_range = FreshIngredientRange::new(start, stop);
            ranges.push(fresh_range);
        }

        // Reduce the number of ranges by checking for overlap and merging overlapping until no
        // more overlaps is found
        let mut overlap_found = true;
        while overlap_found {
            overlap_found = false;

            for i in 0..ranges.len() {
                for j in 0..ranges.len() {
                    if i >= ranges.len() || j >= ranges.len() {
                        continue;
                    }
                    if i == j {
                        continue;
                    }
                    if ranges[i].is_overlapping(&ranges[j]) {
                        let overlapping = ranges[j].clone();
                        ranges[i].update_intersect(&overlapping);
                        overlap_found = true;
                        let _ = ranges.remove(j);
                    }
                }
            }
        }

        FreshIngredients { ranges }
    }

    fn is_fresh(&self, ingredient: usize) -> bool {
        for range in &self.ranges {
            if range.is_fresh(ingredient) {
                return true;
            }
        }

        return false;
    }

    fn fresh_ids(&self) -> usize {
        let mut ids = 0;
        for range in &self.ranges {
            ids += range.fresh_ids();
        }

        ids
    }
}

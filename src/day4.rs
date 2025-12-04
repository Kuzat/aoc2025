use std::{fs::File, io::Read};

pub fn solve() {
    println!("🏂 Day 4");

    let mut file = File::open("input/day4.txt").unwrap();
    let mut input = String::new();
    let _ = file.read_to_string(&mut input);

    let mut grid = Grid::new(&input);

    let mut total_rolls = 0;
    loop {
        let removed = grid.remove_rolls();
        if removed == 0 {
            break;
        }
        total_rolls += removed;
    }

    println!(
        "Total number of rolls of paper that can be accessed by forklift is {}",
        total_rolls
    );
}

#[derive(Debug, Clone)]
struct Pos {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone)]
struct Tile {
    pub pos: Pos,
    pub adjacent_tiles: Vec<usize>,
    pub is_paper_roll: bool,
    pub adjacent_paper_rolls: usize,
}

impl Tile {
    fn new(inp: char, pos: Pos) -> Tile {
        Tile {
            pos,
            adjacent_tiles: Vec::new(),
            is_paper_roll: inp == '@',
            adjacent_paper_rolls: 0,
        }
    }
}

struct Grid {
    tiles: Vec<Tile>,
    width: usize,
    height: usize,
}

impl Grid {
    // Example inpit
    // .@.@@
    // @,,@,
    // ,@,@@
    fn new(input: &str) -> Grid {
        let h = input.lines().count();
        let w = input.lines().next().unwrap().chars().count();
        let mut grid = Grid {
            tiles: Vec::new(),
            width: w,
            height: h,
        };

        let mut y = 0;
        for line in input.lines() {
            let mut x = 0;
            for tile_unparsed in line.chars() {
                let mut tile = Tile::new(tile_unparsed, Pos { x, y });

                grid.add_adjacents(&mut tile);
                grid.tiles.push(tile);

                x += 1;
            }
            y += 1;
        }

        grid
    }

    fn add_adjacents(&mut self, tile: &mut Tile) {
        // Given the current position and tile there, we then check all the surounding tiles
        // add for each add this as adjacent and add that tile as adjacent

        // All pos are capped at 0 min so if tile is at edge is has no adjacent there
        // need to convert from pos to vec index
        for i in -1..=1 {
            for j in -1..=1 {
                if i == 0 && j == 0 {
                    // Skip adding current tile as adjacent
                    continue;
                }

                let pos = Pos {
                    x: tile.pos.x + i,
                    y: tile.pos.y + j,
                };

                if pos.x >= 0
                    && pos.y >= 0
                    && pos.x < (self.width as i32)
                    && pos.y < (self.height as i32)
                {
                    let idx = self.pos_to_index(&pos);
                    let tile_idx = self.pos_to_index(&tile.pos);
                    if let Some(adj_tile) = self.tiles.get_mut(idx) {
                        adj_tile.adjacent_tiles.push(tile_idx);
                        if tile.is_paper_roll {
                            adj_tile.adjacent_paper_rolls += 1;
                        }
                        tile.adjacent_tiles.push(idx);
                        if adj_tile.is_paper_roll {
                            tile.adjacent_paper_rolls += 1;
                        }
                    }
                }
            }
        }
    }

    fn remove_rolls(&mut self) -> usize {
        // Removes rolls by setting the Tile to is_paper_roll to false
        // Returns the number of removed rolls. So we can keeep repeating until no more rolls are
        // left.
        let mut removed_rolls = 0;
        for tile_idx in 0..self.tiles.len() {
            if self.tiles[tile_idx].is_paper_roll && self.tiles[tile_idx].adjacent_paper_rolls < 4 {
                // Can remove this
                // Also need to update adjacent rolls with adjacent_paper_rolls to 1 less since
                // this is now not a paper roll anymore
                self.tiles[tile_idx].is_paper_roll = false;
                removed_rolls += 1;
                for adj_idx in self.tiles[tile_idx].adjacent_tiles.clone() {
                    if let Some(adj_tile) = self.tiles.get_mut(adj_idx) {
                        adj_tile.adjacent_paper_rolls -= 1;
                    }
                }
            }
        }

        removed_rolls
    }

    fn pos_to_index(&self, pos: &Pos) -> usize {
        self.width * (pos.y as usize) + (pos.x as usize)
    }
}

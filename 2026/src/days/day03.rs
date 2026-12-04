use aoc_common::Options;
use std::{
    cmp::min,
    collections::HashSet
};


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Square {
    x1: (usize, usize),
    x2: (usize, usize),
    x3: (usize, usize),
    x4: (usize, usize),
}


#[derive(Debug)]
struct Forest {
    map: Vec<Vec<bool>>,
}
impl Forest {
    /// Parse a forest map from a &str. The input should be provided as ASCII
    /// rows of the same length, containing either . or # where . represents
    /// ground and # represents a tree.
    pub fn from_str(input: &str) -> Result<Self, String> {

        let mut map: Vec<Vec<bool>> = Vec::with_capacity(input.lines().count());
        let mut columns: Option<usize> = None;

        for row in input.lines() {
            let row = row.trim();
            if row.is_empty() {
                continue;
            }

            // Enforce the same number of columns per row.
            // Set the number of columns on the first row.
            if let Some(cols) = columns {
                if row.len() != cols {
                    return Err("Not all rows have a matching length!".to_string())
                }
            } else {
                columns = Some(row.len());
            }

            let mut row_vec: Vec<bool> = Vec::with_capacity(row.len());
            for c in row.chars() {
                match c {
                    '.' => row_vec.push(false),
                    '#' => row_vec.push(true),
                    _ => {
                        return Err(format!("Invalid map character {c}"));
                    }
                }
            }
            map.push(row_vec);
        }

        Ok(Forest { map })
    }

    /// Find all grid aligned squares contained within the map, where each
    /// corner of the square is a tree.
    pub fn find_squares_grid_aligned(&self) -> usize {
        // Use a HashSet to store all variations of a found square. Since we
        // only search forward and down for squares, we should never find
        // duplicates.
        let mut squares_found: HashSet<Square> = HashSet::new();

        for y in 0..self.map.len() {
            for x in 0 .. self.map[y].len() {
                if !self.map[y][x] {
                    continue;
                }

                // We have a tree! Use an offset to check increasing distances 
                // from the current position to find squares.
                // Limit the offset to the smallest distance we can travel to an
                // edge.
                // Note: Only detect squares forward and down. If squares exist
                //       behind and up, they will get detected by the forward
                //       down approach.
                let max_offset = min(
                    self.map.len()-y,
                    self.map[y].len()-x
                );
                for offset in 1..max_offset {
                    let oy = y + offset;
                    let ox = x + offset;

                    if self.map[y][ox] && self.map[oy][x] && self.map[oy][ox] {
                        let sq = Square {
                            x1: (x, y),
                            x2: (ox, y),
                            x3: (x, oy),
                            x4: (ox, oy)
                        };
                        // We found a square!!!!!
                        // Check if we have it already, or insert it
                        if let None = squares_found.get(&sq) {
                            squares_found.insert(sq);
                        }
                        
                    }
                }
            }
        }

        squares_found.len()
    }

    /// Find all squares contained within the map, where each corner of the 
    /// square is a tree. The squares do not need to be "grid aligned" and can
    /// be rotated.
    pub fn find_all_squares(&self, opts: &Options) -> usize {
        // Use a HashSet to store all variations of a found square. Since we
        // only search forward and down for squares, we should never find
        // duplicates.
        let mut squares_found: HashSet<Square> = HashSet::new();

        for y in 0..self.map.len() {
            for x in 0 .. self.map[y].len() {
                if !self.map[y][x] {
                    continue;
                }
                if opts.debug { eprintln!("Tree at {x},{y}"); }

                // We have a tree! Use an offset to check increasing distances 
                // from the current position to find squares.
                // Limit the offset to the smallest distance we can travel to an
                // edge.
                // Note: Only detect squares forward and down. If squares exist
                //       behind and up, they will get detected by the forward
                //       down approach.
                let max_offset = min(
                    self.map.len()-y-1,
                    self.map[y].len()-x-1
                );
                if opts.debug { eprintln!("Max offset is {max_offset}"); }
                for offset in 1..=max_offset {
                    let oy = y + offset;
                    let ox = x + offset;
                    let max_rotation = min(
                        self.map.len()-oy-1,
                        x,
                    );
                    if opts.debug { eprintln!("Max rotation is {max_rotation}"); }
                    
                    for rotation in 0..=max_rotation {
                        if opts.debug { eprintln!("offset={offset}, rotation={rotation}"); }
                        if opts.debug && self.map[y+rotation][ox] { eprintln!("Tree at {},{}", ox, y+rotation); }
                        if opts.debug && self.map[oy][x-rotation] { eprintln!("Tree at {},{}", x-rotation, oy); }
                        if opts.debug && self.map[oy+rotation][ox-rotation] { eprintln!("Tree at {},{}", ox-rotation, oy+rotation); }
                        if self.map[y+rotation][ox] && self.map[oy][x-rotation] && self.map[oy+rotation][ox-rotation] {
                            if opts.debug { eprintln!("That's a square!"); }
                            let sq = Square {
                                x1: (x, y),
                                x2: (ox, y+rotation),
                                x3: (x-rotation, oy),
                                x4: (ox-rotation, oy+rotation)
                            };
                            // We found a square!!!!!
                            // Check if we have it already, or insert it
                            if let None = squares_found.get(&sq) {
                                squares_found.insert(sq);
                            }
                            
                        }
                    }
                }
            }
        }

        squares_found.len()
    }
}

pub fn part1(input: &str, opts: &Options) -> Result<String, String> {
    let forest = Forest::from_str(input)?;

    if opts.debug { eprintln!("{:?}", forest); }

    Ok(forest.find_squares_grid_aligned().to_string())
}


pub fn part2(input: &str, opts: &Options) -> Result<String, String> {
    let forest = Forest::from_str(input)?;

    if opts.debug { eprintln!("{:?}", forest); }

    Ok(forest.find_all_squares(opts).to_string())
}


#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE101: &str = "#...#\n.....\n.....\n.....\n#...#"; //1
    const EXAMPLE102: &str = ".#..#\n.....\n.....\n.#..#\n....."; //1
    const EXAMPLE103: &str = ".....\n.....\n.##..\n.##..\n....."; //1
    const EXAMPLE104: &str = "#.###\n.##.#\n##.##\n.#.#.\n.##.#"; //1
    const EXAMPLE105: &str = "#..#\n.##.\n.##.\n#..#"; //2
    const EXAMPLE106: &str = "#...#\n.....\n..#.#\n.....\n#.#.#"; //2
    const EXAMPLE107: &str = "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"; //2
    const EXAMPLE108: &str = ".##..\n.##.#\n.....\n#.##.\n..##."; //2
    const EXAMPLE109: &str = "#.#.#\n.....\n#.#.#\n.....\n#.#.#"; //5
    const EXAMPLE110: &str = "#####\n#####\n#####\n#####\n#####"; //30

    const EXAMPLE201: &str = "#...#\n.....\n.....\n.....\n#...#"; //1
    const EXAMPLE202: &str = ".#...\n....#\n.....\n#....\n...#."; //1
    const EXAMPLE203: &str = "..#..\n.....\n#...#\n.....\n..#.."; //1
    const EXAMPLE204: &str = "....#..\n.......\n#......\n.......\n......#\n.......\n..#...."; //1
    const EXAMPLE205: &str = "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"; //6
    const EXAMPLE206: &str = "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."; //6
    const EXAMPLE207: &str = "#.###\n.##.#\n##.##\n.#.#.\n.##.#"; //5
    const EXAMPLE208: &str = "#######\n#######\n#######\n#######\n#######\n#######\n#######"; //196

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(EXAMPLE101, &Options::default()).unwrap(),
            "1"
        );
        assert_eq!(
            part1(EXAMPLE102, &Options::default()).unwrap(),
            "1"
        );
        assert_eq!(
            part1(EXAMPLE103, &Options::default()).unwrap(),
            "1"
        );
        assert_eq!(
            part1(EXAMPLE104, &Options::default()).unwrap(),
            "1"
        );
        assert_eq!(
            part1(EXAMPLE105, &Options::default()).unwrap(),
            "2"
        );
        assert_eq!(
            part1(EXAMPLE106, &Options::default()).unwrap(),
            "2"
        );
        assert_eq!(
            part1(EXAMPLE107, &Options::default()).unwrap(),
            "2"
        );
        assert_eq!(
            part1(EXAMPLE108, &Options::default()).unwrap(),
            "2"
        );
        assert_eq!(
            part1(EXAMPLE109, &Options::default()).unwrap(),
            "5"
        );
        assert_eq!(
            part1(EXAMPLE110, &Options::default()).unwrap(),
            "30"
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(EXAMPLE201, &Options::default()).unwrap(),
            "1"
        );
        assert_eq!(
            part2(EXAMPLE202, &Options::default()).unwrap(),
            "1"
        );
        assert_eq!(
            part2(EXAMPLE203, &Options::default()).unwrap(),
            "1"
        );
        assert_eq!(
            part2(EXAMPLE204, &Options::default()).unwrap(),
            "1"
        );
        assert_eq!(
            part2(EXAMPLE205, &Options::default()).unwrap(),
            "6"
        );
        assert_eq!(
            part2(EXAMPLE206, &Options::default()).unwrap(),
            "6"
        );
        assert_eq!(
            part2(EXAMPLE207, &Options::default()).unwrap(),
            "5"
        );
        assert_eq!(
            part2(EXAMPLE208, &Options::default()).unwrap(),
            "196"
        );
    }
}

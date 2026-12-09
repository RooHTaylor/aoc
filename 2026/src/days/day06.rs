use aoc_common::Options;
use std::{
    io::{self, Write},
    collections::{HashMap, HashSet}
};


/// Parse a str list of light IDs and their connections to create a HashMap of
/// all the unique lights and which light IDs they connect to.
fn parse_light_map(input: &str) -> HashMap<usize, Vec<usize>> {
    // Generate a list of all the lights and connections.
    let mut lights: HashMap<usize, Vec<usize>> = HashMap::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        // Split on the - to get the light id and the connection ids
        let line: Vec<&str> = line.split('-').collect();
        let id: usize = line[0].parse().unwrap();
        // Split on , to get the connections
        let connections: Vec<usize> = line[1]
            .split(',')
            .map(|c| c.parse().unwrap())
            .collect();

        lights.entry(id).and_modify(|c| {
            // If light id already existed in the grid, then loop over the new
            // connections and add them to the list if they aren't already there
            for cid in &connections {
                if !c.contains(&cid) {
                    c.push(cid.clone());
                }
            }
        }).or_insert(connections.clone());
        // Loop over each of the connections and add the light id to their
        // list of connections as well, since connections are bi-directional.
        for cid in connections {
            lights.entry(cid).and_modify(|c| {
                if !c.contains(&id) {
                    c.push(id);
                }
            }).or_insert(vec![id]);
        }
    }

    lights
}


/// Generate a grid from a HashMap of light IDs and list of connections.
/// The input data should produce a square grid.
fn generate_grid(
    lights: HashMap<usize, Vec<usize>>,
    opts: &Options
) -> Vec<Vec<usize>> {
    // Generate the grid. Start with the top row (Note: since HashMaps are not
    // ordered, the first corner we encounter will start the "top" row)
    // For the remainaing rows, loop until we process the rest of the lights,
    // checking the next light that connects to the next light in the row above.
    let mut grid: Vec<Vec<usize>> = Vec::new();
    let mut row: Vec<usize> = Vec::new();
    // Find a corner (only 2 connections). This will start the "top" row.
    let corner = lights
        .iter()
        .find(|v| v.1.len() == 2)
        .unwrap();
    if opts.debug { eprintln!("Found starting corner light: {}", corner.0); }
    row.push(corner.0.clone());

    let mut current_light_id = *corner.0;
    let mut previous_light_id = *corner.0;

    // Build the top row
    loop {
        // Find the next light id that has 2 or 3 connections (corner or edge)
        let next_light_id = lights
            .get(&current_light_id)
            .unwrap()
            .iter()
            .find(|&v| {
                if opts.debug {
                    eprintln!("checking {} - it has {} connections, (is {}={})",
                        v,
                        &lights.get(v).unwrap().iter().len(),
                        previous_light_id,
                        previous_light_id == *v
                    );
                }
                [2,3].contains(
                    &lights
                        .get(v)
                        .unwrap()
                        .iter()
                        .len()
                ) && previous_light_id != *v
            })
            .unwrap();
        if opts.debug { eprintln!("Found next light: {}", next_light_id); }
        row.push(next_light_id.clone());
        if lights.get(next_light_id).unwrap().len() == 2 {
            // top row is done when we get to the next corner
            previous_light_id = current_light_id;
            current_light_id = *next_light_id;
            break;
        }
        previous_light_id = current_light_id;
        current_light_id = *next_light_id;
    }
    if opts.debug { eprintln!("Top row: {:?}", row); }
    grid.push(row.clone());

    // Build the rest of the grid by referencing the previous row.
    let mut previous_row = row;
    let mut row = Vec::with_capacity(previous_row.len());
    let mut right_fill = true;
    loop {
        // Find the next light id that also connects to the next light in the
        // previous row
        let next_light_idx = if right_fill {
            previous_row.len() - row.len() - 1
        } else {
            row.len()
        };
        let next_light_id = match lights
            .get(&current_light_id)
            .unwrap()
            .iter()
            .find(|&v| {
                if opts.debug {
                    eprintln!("Checking {} - it connects to {} (is {}={}) (seen={})",
                        v,
                        &previous_row[next_light_idx],
                        previous_light_id,
                        previous_light_id == *v,
                        grid.iter().any(|c| c.contains(v))
                    );
                }
                lights
                    .get(v)
                    .unwrap()
                    .contains(&previous_row[next_light_idx])
                && previous_light_id != *v
                && !grid.iter().any(|c| c.contains(v))
            }) {
                Some(n) => n,
                None => break
            };
        if opts.debug { eprintln!("Found next light: {}", next_light_id); }
        if right_fill {
            let mut new_row = vec![next_light_id.clone()];
            new_row.append(&mut row);
            row = new_row;
        } else {
            row.push(next_light_id.clone());
        }
        if (
            lights.get(next_light_id).unwrap().len() == 2 
            || lights.get(next_light_id).unwrap().len() == 3
        ) && row.len() == previous_row.len() {
            // row is done
            if opts.debug { eprintln!("Row: {:?}", row); }
            grid.push(row.clone());
            previous_row = row;
            row = Vec::with_capacity(previous_row.len());
            right_fill = !right_fill;
        }
        previous_light_id = current_light_id;
        current_light_id = *next_light_id;
    }

    grid
}


/// Rotate a grid to the right. Column 0 becomes row 0, etc.
fn rotate_grid(grid: &Vec<Vec<usize>>) -> Vec<Vec<usize>> {
    // If the grid is empty, return an empty grid.
    if grid.len() < 1 {
        return Vec::new();
    }
    let mut new_grid = Vec::with_capacity(grid.len());

    for x in 0..grid[0].len() {
        let mut new_row = Vec::with_capacity(grid[0].len());
        for y in (0..grid.len()).rev() {
            new_row.push(grid[y][x].clone());
        }
        new_grid.push(new_row.clone());
    }

    new_grid
}

/// Flip a grid. Row 0 becomes last row etc.
fn flip_grid(grid: &Vec<Vec<usize>>) -> Vec<Vec<usize>> {
    let mut new_grid = Vec::with_capacity(grid.len());

    for y in (0..grid.len()).rev() {
        new_grid.push(grid[y].clone());
    }

    new_grid
}


/// Print a grid
fn print_grid(grid: &Vec<Vec<usize>>, width: usize) {

    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            print!("{:>width$}", grid[y][x]);
        }
        print!("\n");
    }
    print!("\n");
    io::stdout().flush().unwrap();
}


/// Search a grid for values and return their x,y coordinates
fn search_grid(
    grid: &Vec<Vec<usize>>,
    search_keys: &mut HashSet<usize>
) -> Option<HashMap<usize, (usize, usize)>> {
    let mut found_coordinates: HashMap<usize, (usize, usize)> = HashMap::new();
    'rows: for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if search_keys.remove(&grid[y][x]) {
                found_coordinates.insert(grid[y][x], (x, y));
            }

            if search_keys.is_empty() {
                break 'rows;
            }
        }
    }

    if found_coordinates.len() > 0 {
        Some(found_coordinates)
    } else {
        None
    }
}

pub fn part1(input: &str, opts: &Options) -> Result<String, String> {

    let lights = parse_light_map(input);
    if opts.debug { eprintln!("{:?}", lights); }

    let grid = generate_grid(lights, opts);
    if opts.debug { eprintln!("Grid: {:?}", grid); }

    let half = grid.len() / 2;
    if opts.debug { eprintln!("Middle idx: {}", half); }

    Ok(grid[half][half].to_string())
}


pub fn part2(input: &str, opts: &Options) -> Result<String, String> {
    
    let lights = parse_light_map(input);
    let width = lights
        .iter()
        .map(|v| v.0.to_string().len())
        .max()
        .unwrap_or(0) + 1;
    if opts.debug { eprintln!("{:?}", lights); }

    let mut grid = generate_grid(lights, opts);
    if opts.debug { eprintln!("Grid: {:?}", grid); }

    // Check the example values when testing
    let fixed_coordinates: [(usize, usize, usize); 3] = if opts.example {
        [
            (1, 11, 20), (2, 10, 22), (3, 12, 20)
        ]
    } else {
        [
            (1, 47, 30), (2, 29, 59), (3, 56, 35)
        ]
    };

    // Since the grid size change must be uniform to maintain a square, compare
    // delta of the coordinates to find the correct orientation. The delta should
    // be the same across all three coordinates, and will be used to transform
    // the answer coordinates
    let mut rotations = 0u8;
    let dx: usize;
    let dy: usize;
    loop {
        let mut search_keys: HashSet<usize> = [1, 2, 3].into();
        let Some(found_coordinates) = search_grid(&grid, &mut search_keys) 
        else {
            return Err(format!("Couldn't find any values in the grid"));
        };

        let one = found_coordinates.get(&1).unwrap();
        let two = found_coordinates.get(&2).unwrap();
        let three = found_coordinates.get(&3).unwrap();

        if opts.debug { eprintln!("1={:?}, 2={:?}, 3={:?}", one, two, three); }

        let d_one_x = fixed_coordinates[0].1 - one.0;
        let d_one_y = fixed_coordinates[0].2 - one.1;
        let d_two_x = fixed_coordinates[1].1 - two.0;
        let d_two_y = fixed_coordinates[1].2 - two.1;
        let d_three_x = fixed_coordinates[2].1 - three.0;
        let d_three_y = fixed_coordinates[2].2 - three.1;

        if opts.debug {
            eprintln!("d1={},{}  d2={},{}  d3={},{}", d_one_x,d_one_y, d_two_x,
                d_two_y, d_three_x, d_three_y);
        }


        if 
            d_one_x == d_two_x && d_two_x == d_three_x &&
            d_one_y == d_two_y && d_two_y == d_three_y
        {
            dx = d_one_x;
            dy = d_one_y;
            if opts.debug {
                eprintln!("The grid is now aligned. dx={}  dy={}", dx, dy);
            }
            break;
        }

        if rotations > 4 {
            grid = flip_grid(&grid);
            rotations = 0;
        } else {
            grid = rotate_grid(&grid);
            rotations += 1;
        }

        if opts.debug { print_grid(&grid, width); }
    }

    if opts.debug { print_grid(&grid, width); }

    let wanted_id = if opts.example {
        7
    } else {
        2026
    };
    let mut search_keys: HashSet<usize> = [wanted_id].into();
    let Some(found_coordinates) = search_grid(&grid, &mut search_keys) 
    else {
        return Err(format!("Couldn't find the wanted value in the grid."));
    };
    let wanted_coordinates = found_coordinates.get(&wanted_id).unwrap();

    Ok(format!("{},{}", wanted_coordinates.0 + dx, wanted_coordinates.1 + dy))
}


#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE101: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(EXAMPLE101, &Options::default()).unwrap(),
            "6"
        );
    }

    #[test]
    fn part2_example() {
        let mut opts = Options::default();
        opts.example = true;
        assert_eq!(
            part2(EXAMPLE101, &opts).unwrap(),
            "12,22"
        );
    }
}

use aoc_common::Options;
use std::fmt;


/// 6 possible Waypoints, each with an isize representation
#[repr(isize)]
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Copy, Clone)]
enum Waypoint {
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6
}
impl fmt::Display for Waypoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Waypoint::Red => write!(f, "Red (1)"),
            Waypoint::Orange => write!(f, "Orange (2)"),
            Waypoint::Yellow => write!(f, "Yellow (3)"),
            Waypoint::Green => write!(f, "Green (4)"),
            Waypoint::Blue => write!(f, "Blue (5)"),
            Waypoint::Violet => write!(f, "Violet (6)")
        }
    }
}
impl TryFrom<char> for Waypoint {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'R' | 'r' => Ok(Waypoint::Red),
            'O' | 'o' => Ok(Waypoint::Orange),
            'Y' | 'y' => Ok(Waypoint::Yellow),
            'G' | 'g' => Ok(Waypoint::Green),
            'B' | 'b' => Ok(Waypoint::Blue),
            'V' | 'v' => Ok(Waypoint::Violet),
            _ => Err(format!("Invalid waypoint character: '{}'", c)),
        }
    }
}
impl TryFrom<isize> for Waypoint {
    type Error = String;

    fn try_from(n: isize) -> Result<Self, Self::Error> {
        match n {
            1 => Ok(Waypoint::Red),
            2 => Ok(Waypoint::Orange),
            3 => Ok(Waypoint::Yellow),
            4 => Ok(Waypoint::Green),
            5 => Ok(Waypoint::Blue),
            6 => Ok(Waypoint::Violet),
            _ => Err(format!("Invalid waypoint digit representation: '{}'", n)),
        }
    }
}


/// Each Waypoint is a maximum of 6 units from any other waypoint. Subtracting
/// the next waypoint from the current (represented as 1-6) will give either a
/// positive distance, or a 0 or negative distance up to -5. In the <= 0 case 
/// add 6 to wrap back to the positive distance range, as any move will be 
/// positive d.
pub fn part1(input: &str, opts: &Options) -> Result<String, String> {

    let mut distance_travelled: usize = 0;
    let mut current_waypoint = Waypoint::Red;

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        for c in line.chars() {
            let next_waypoint: Waypoint = c.try_into()?;

            let mut d = next_waypoint as isize - current_waypoint as isize;
            if d <= 0 {
                d += 6;
            }

            if opts.debug { eprintln!("Moving {} spaces from {} to {}", d, current_waypoint, next_waypoint); }

            distance_travelled += d as usize;
            current_waypoint = next_waypoint;
        }
    }

    Ok(distance_travelled.to_string())
}


/// Parse the full list of instructions and then search the list for the maximum
/// change possible, removing the most optimal move until the program has been 
/// fully executed
pub fn part2(input: &str, opts: &Options) -> Result<String, String> {

    let mut program: Vec<Waypoint> = Vec::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        for c in line.chars() {
            let next_waypoint: Waypoint = c.try_into()?;
            program.push(next_waypoint);
        }
    }

    if opts.debug { eprintln!("{:?}", program); }

    let mut new_program: Vec<Waypoint> = Vec::with_capacity(program.len());
    let mut distance_travelled: usize = 0;
    let mut current_waypoint = Waypoint::Red;

    // Continue until we have no instructions left.
    while program.len() > 0 {
        // Find the best distance to travel. Max distance is 6, min is 1
        'target_d_loop: for target_distance in (1..=6).rev() {
            if opts.debug { eprintln!("Checking for a move that would equal distance {}", target_distance); }
            // Search the program for a move that would equal the target distance
            for i in 0..program.len() {
                let mut d = program[i] as isize - current_waypoint as isize;
                if d <= 0 {
                    d += 6;
                }
                // If we find the target distance, remove the instruction from
                // the program. Use swap remove for efficiency, since the program
                // order is irrelevant.
                if d == target_distance {
                    if opts.debug { eprintln!("Best move is {} to {} from instruction {}", d, program[i], i); }
                    let next_waypoint = program.swap_remove(i);
                    new_program.push(next_waypoint.clone());
                    current_waypoint = next_waypoint;
                    distance_travelled += d as usize;
                    // Stop searching for optimal targets for this element
                    // when we find one.
                    break 'target_d_loop;
                }
            }
        }
    }

    if opts.debug { eprintln!("{:?}", new_program); }

    Ok(distance_travelled.to_string())
}


#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE101: &str = "obbvb";
    const EXAMPLE102: &str = "roygbv";
    const EXAMPLE103: &str = "vbgyor";
    const EXAMPLE104: &str = "vvvvvv";
    const EXAMPLE201: &str = "rybryb"; //rrbbyy
    const EXAMPLE202: &str = "vrvbvg"; //rvvvbg
    const EXAMPLE203: &str = "groovyyoyo";
    const EXAMPLE204: &str = "roygbvroygbvroygbv";

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(EXAMPLE101, &Options::default()).unwrap(),
            "16"
        );
        assert_eq!(
            part1(EXAMPLE102, &Options::default()).unwrap(),
            "11"
        );
        assert_eq!(
            part1(EXAMPLE103, &Options::default()).unwrap(),
            "30"
        );
        assert_eq!(
            part1(EXAMPLE104, &Options::default()).unwrap(),
            "35"
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(EXAMPLE201, &Options::default()).unwrap(),
            "32"
        );
        assert_eq!(
            part2(EXAMPLE202, &Options::default()).unwrap(),
            "33"
        );
        assert_eq!(
            part2(EXAMPLE203, &Options::default()).unwrap(),
            "55"
        );
        assert_eq!(
            part2(EXAMPLE204, &Options::default()).unwrap(),
            "103"
        );
    }
}
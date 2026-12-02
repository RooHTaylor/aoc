use aoc_common::Options;
use std::{
    fmt,
    collections::HashMap
};


/// 6 possible Waypoints, each with an isize representation
#[repr(isize)]
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Copy, Clone, Hash)]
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
pub fn part2(input: &str, _opts: &Options) -> Result<String, String> {

    let mut waypoint_counts: HashMap<Waypoint, usize> = HashMap::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        for c in line.chars() {
            let wp: Waypoint = c.try_into()?;
            waypoint_counts
                .entry(wp)
                .and_modify(|c| *c += 1)
                .or_insert(1);
        }
    }

    let mut distance_travelled: usize = 0;
    let mut current_waypoint = Waypoint::Red;
    let possible_waypoints: [Waypoint; 6] = [
        Waypoint::Red, Waypoint::Orange, Waypoint::Yellow, Waypoint::Green,
        Waypoint:: Blue, Waypoint:: Violet
    ];

    let mut target_distance = 6;
    'main: loop {
        for wp in possible_waypoints {
            let mut d = wp as isize - current_waypoint as isize;
            if d <= 0 {
                d += 6;
            }

            // If the waypoint still has options left and it gives us the target
            // distance then remove one from the count and add the distance.
            if *waypoint_counts.get(&wp).unwrap_or(&0) > 0 && d == target_distance {
                waypoint_counts.entry(wp).and_modify(|c| *c -= 1);
                distance_travelled += d as usize;

                current_waypoint = wp;
                target_distance = 6;
                continue 'main;
            }
        }

        // If we're here, we've checked all possible waypoints for a match and 
        // there are none. Try a lower target distance.
        target_distance -= 1;
        if target_distance == 0 {
            // If we're here then there are no waypoints left that result in a 
            // positive distance travelled.
            break;
        }
    }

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
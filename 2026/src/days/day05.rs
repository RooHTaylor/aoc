use aoc_common::Options;
use std::{collections::{BTreeMap, HashSet}, str::FromStr};


#[derive(Debug, Clone, Eq, PartialEq, Hash)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace((u8, u8)),
    Octal,
    Backspace
}
impl FromStr for Button {
    type Err = String;

    /// Convert a string into a button.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Strip the [ and ]
        let s = s
            .strip_prefix('[')
            .unwrap_or(s)
            .strip_suffix(']')
            .unwrap_or(s);

        // For oct or bksp it's simple
        let button = if s == "oct" {
            Button::Octal
        } else if s == "bksp" {
            Button::Backspace
        // for append, mul, div, and repl parse the numbers into a u8
        } else if let Ok(n) = s.parse::<u8>() {
            Button::Append(n)
        } else if let Some(n) = s.strip_prefix('*') {
            let n = match n.parse::<u8>() {
                Ok(n) => n,
                Err(e) => {
                    return Err(
                        format!("Invalid number in instruction: {} {}", s, e)
                    )
                }
            };
            Button::Multiply(n)
        } else if let Some(n) = s.strip_prefix('/') {
            let n = match n.parse::<u8>() {
                Ok(n) => n,
                Err(e) => {
                    return Err(
                        format!("Invalid number in instruction: {} {}", s, e)
                    )
                }
            };
            Button::Divide(n)
        } else if let Some(n) = s.split_once("->") {
            let n1 = match n.0.parse::<u8>() {
                Ok(n) => n,
                Err(e) => {
                    return Err(
                        format!("Invalid number in instruction: {} {}", s, e)
                    )
                }
            };
            let n2 = match n.1.parse::<u8>() {
                Ok(n) => n,
                Err(e) => {
                    return Err(
                        format!("Invalid number in instruction: {} {}", s, e)
                    )
                }
            };
            Button::Replace((n1, n2))
        } else {
            return Err(format!("Invalid instruction {}", s))
        };

        Ok(button)
    }
}
impl Button {
    /// Simulate a button press on a provided screen.
    fn press(&self, screen: usize) -> usize {
        match self {
            // For append, append n onto the end of the screen
            Button::Append(n) => {
                // Should be OK to use unwrap here
                // An append that pushes usize over usize::MAX which will cause
                // this to panic. However, that is condsidered to be invalid input
                format!("{}{}", screen, n).parse::<usize>().unwrap()
            },
            // For multiply, multiply the screen by n
            Button::Multiply(n) => {
                screen * *n as usize
            },
            // For divide, divide the screen by n (round down)
            Button::Divide(n) => {
                screen / *n as usize
            },
            // For replace, convert to a string and replace all instances of n1
            // with n2
            Button::Replace((n1, n2)) => {
                screen
                    .to_string()
                    .replace(&n1.to_string(), &n2.to_string())
                    .parse::<usize>()
                    .unwrap_or(0)
            },
            // Convert the screen into it's octal format
            Button::Octal => {
                format!("{:o}", screen).parse::<usize>().unwrap()
            },
            // Remove the right-most digit, or be 0
            Button::Backspace => {
                let mut s = screen.to_string();
                if s.len() > 0 {
                    s.truncate(s.len()-1);
                }
                if s.is_empty() {
                    s.push('0');
                }
                s.parse::<usize>().unwrap()
            },
        }
    }
}


/// Recursively try to press each button up to a maximum, and save all the 
/// unique screens created.
fn press_buttons_recursively(
    buttons: &Vec<Button>,
    max_presses: &usize,
    screen: usize,
    button_presses: &Vec<Button>,
    found_numbers: &mut BTreeMap<usize, Vec<Button>>,
    opts: &Options
) {
    for button in buttons {
        let mut new_button_presses = button_presses.clone();
        new_button_presses.push(button.clone());
        let new_screen = button.press(screen);
        if new_button_presses.len() >= *max_presses {
            if opts.debug { eprintln!("Found 3: {} - {:?}", new_screen, new_button_presses); }
            found_numbers.entry(new_screen).or_insert(new_button_presses);
        } else {
            press_buttons_recursively(buttons, max_presses, new_screen, &new_button_presses, found_numbers, opts);
        }
    }
}


pub fn part1(input: &str, opts: &Options) -> Result<String, String> {

    let buttons: Vec<Button> = input
        .trim()
        .split(' ')
        .map(|s| Button::from_str(s))
        .collect::<Result<_, _>>()?;

    if opts.debug { eprintln!("{:?}", buttons); }

    let max_presses = 3;
    let button_presses: Vec<Button> = Vec::with_capacity(max_presses);
    let screen = 0;
    let mut found_numbers: BTreeMap<usize, Vec<Button>> = BTreeMap::new();
    found_numbers.insert(screen, vec![]);

    press_buttons_recursively(&buttons, &max_presses, screen, &button_presses, &mut found_numbers, opts);

    let sum: usize = found_numbers
        .keys().sum();

    if opts.debug {
        eprintln!("Found: {:?}", found_numbers);
    }
    
    Ok(sum.to_string())
}


/// Recursively try to press each button and save all the unique screens
/// created. Skip buttons that cause the number of digits on the screen to 
/// exceed 4. Includes path caching so we don't go down the same paths again
fn press_buttons_recursively_unlimited(
    buttons: &Vec<Button>,
    screen: usize,
    button_presses: &Vec<Button>,
    found_numbers: &mut BTreeMap<usize, Vec<Button>>,
    press_history: &mut HashSet<Vec<Button>>,
    opts: &Options
) {
    for button in buttons {
        // Simulate the new screen and continue if it is larger than 4 digits
        let new_screen = button.press(screen);
        if new_screen > 9999 {
            continue
        }

        // Check if we have seen the current sequence of button presses, and 
        // save it if we haven't. Skip if we have.
        let mut new_button_presses = button_presses.clone();
        new_button_presses.push(button.clone());
        // We've already seen this sequence
        if press_history.contains(&new_button_presses) {
            continue;
        } else {
            press_history.insert(new_button_presses.clone());
        }
        
        // If we have a number that we've never seen, save it and recurse. If we
        // have seen the number already we do nothing.
        if !found_numbers.contains_key(&new_screen) {
            if opts.debug {
                eprintln!("Found: {} - {:?}", new_screen, new_button_presses);
            }
            found_numbers.insert(new_screen,new_button_presses.clone());

            press_buttons_recursively_unlimited(
                buttons,
                new_screen,
                &new_button_presses,
                found_numbers,
                press_history,
                opts
            );
        }
    }
}


pub fn part2(input: &str, opts: &Options) -> Result<String, String> {

    let buttons: Vec<Button> = input
        .trim()
        .split(' ')
        .map(|s| Button::from_str(s))
        .collect::<Result<_, _>>()?;

    if opts.debug { eprintln!("{:?}", buttons); }

    let button_presses: Vec<Button> = Vec::new();
    let screen = 0;
    let mut found_numbers: BTreeMap<usize, Vec<Button>> = BTreeMap::new();
    let mut press_history: HashSet<Vec<Button>> = HashSet::new();
    found_numbers.insert(screen, vec![]);

    press_buttons_recursively_unlimited(
        &buttons,
        screen,
        &button_presses,
        &mut found_numbers,
        &mut press_history,
        opts
    );

    let sum: usize = found_numbers
        .keys().sum();

    if opts.debug {
        eprintln!("Found: {:?}", found_numbers);
    }
    
    Ok(sum.to_string())
}


#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE101: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(EXAMPLE101, &Options::default()).unwrap(),
            "4268"
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(EXAMPLE101, &Options::default()).unwrap(),
            "35332647"
        );
    }
}

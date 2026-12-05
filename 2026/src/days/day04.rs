use aoc_common::Options;
use std::cmp::min;


fn solve_barcode(barcode: &Vec<char>, opts: &Options) -> usize {

    let mut solution = barcode.len();
    
    'sl: for slice_length in 1..barcode.len() {
        let mut slice_attempt = barcode[0..slice_length].to_vec();
        if opts.debug { eprintln!("Trying pattern {:?}", slice_attempt);}
        
        let mut test_pointer = slice_length;
        while test_pointer < barcode.len() {
            if opts.debug {
                eprintln!("Comparing to slice {:?}",
                    &barcode[
                        test_pointer
                        ..
                        min(test_pointer+slice_length, barcode.len())
                    ]
                );
            }

            for i in 0..slice_length {
                if test_pointer+i >= barcode.len() {
                    continue;
                }
                let barcode_char = &barcode[test_pointer+i];
                if opts.debug { eprintln!("Comparing {} to {}", barcode_char, slice_attempt[i]); }

                if slice_attempt[i] == '?' && *barcode_char != '?' {
                    if opts.debug { eprintln!("Setting ? to {}", barcode_char); }
                    slice_attempt[i] = *barcode_char;
                    continue;
                } else if *barcode_char != '?' && slice_attempt[i] != *barcode_char {
                    if opts.debug { eprintln!("Invaild pattern! {:?}", slice_attempt); }
                    continue 'sl;
                }

            }

            test_pointer += slice_length;
        }
        solution = slice_length;
        break;
    }

    return solution
}

pub fn part1(input: &str, opts: &Options) -> Result<String, String> {
    
    let mut sum = 0;
    
    for line in input.lines() {
        let line: Vec<char> = line.trim().chars().collect();
        if line.is_empty() {
            continue;
        }

        sum += solve_barcode(&line, opts)
    }
    

    Ok(sum.to_string())
}


pub fn part2(input: &str, opts: &Options) -> Result<String, String> {
    
    let mut full_barcode: Vec<char> = Vec::new();
    for line in input.lines() {
        let mut line: Vec<char> = line.trim().chars().collect();
        if line.is_empty() {
            continue;
        }
        full_barcode.append(&mut line);
    }

    if opts.debug { eprintln!("Full barcode: {:?}", full_barcode); }

    Ok(solve_barcode(&full_barcode, opts).to_string())
}


#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE101: &str = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
    const EXAMPLE201: &str = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(EXAMPLE101, &Options::default()).unwrap(),
            "16"
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(EXAMPLE201, &Options::default()).unwrap(),
            "16"
        );
    }
}

use aoc_common::Options;
use std::collections::BTreeMap;


/// Find the top 3 most common IDs in the input and multiply them together
/// Note: Though not specifically decalred in the problem, matching counts
///       will sort by ID - i.e. the larger ID is prefered in the top 3.
pub fn part1(input: &str, opts: & Options) -> Result<String, String> {

    // Keep track of the total occurences of each id
    let mut occurrences: BTreeMap<usize, usize> = BTreeMap::new();
    
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let id = line
            .parse::<usize>()
            .expect(format!("Invalid ID: {}", line).as_str());
        
        let current_id_count = occurrences
            .entry(id)
            .and_modify(|c| *c += 1)
            .or_insert(1);

        if opts.debug { eprintln!("Got {} - Counted {} {}'s", id, current_id_count, id); }
    }

    // The BTree will already be sorted by key - we need to sort by count
    let mut sorted: Vec<_> = occurrences.iter().collect();
    sorted.sort_by(|(id1, count1), (id2, count2)| 
        count2.cmp(count1).then_with(|| id2.cmp(id1)));
    if opts.debug { eprintln!("{:?}", sorted); }

    let product = sorted[0].0 * sorted[1].0 * sorted[2].0;

    Ok(product.to_string())
}


/// Find the top 3 least common IDs in the input and multiply them together
/// Note: Though not specifically decalred in the problem, matching counts
///       will sort by ID - i.e. the larger ID is prefered in the top 3.
pub fn part2(input: &str, opts: & Options) -> Result<String, String> {

    // Keep track of the total occurences of each id
    let mut occurrences: BTreeMap<usize, usize> = BTreeMap::new();
    
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let id = line
            .parse::<usize>()
            .expect(format!("Invalid ID: {}", line).as_str());
        
        let current_id_count = occurrences
            .entry(id)
            .and_modify(|c| *c += 1)
            .or_insert(1);

        if opts.debug { eprintln!("Got {} - Counted {} {}'s", id, current_id_count, id); }
    }

    // The BTree will already be sorted by key - we need to sort by count
    let mut sorted: Vec<_> = occurrences.iter().collect();
    sorted.sort_by(|(id1, count1), (id2, count2)| 
        count1.cmp(count2).then_with(|| id1.cmp(id2)));
    if opts.debug { eprintln!("{:?}", sorted); }

    let product = sorted[0].0 * sorted[1].0 * sorted[2].0;

    Ok(product.to_string())
}


#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE101: &str = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(EXAMPLE101, &Options::default()).unwrap(),
            "186276"
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(EXAMPLE101, &Options::default()).unwrap(),
            "193050"
        );
    }
}
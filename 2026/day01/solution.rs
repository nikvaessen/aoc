use std::fs;
use std::io;

use std::collections::HashMap;

fn main() -> io::Result<()> {
    let input = fs::read_to_string("input.txt")?;

    let mut frequencies: HashMap<i16, i16> = HashMap::new();

    for x_str in input.split("\n") {
        let x: i16 = match x_str.parse() {
            Ok(e) => e,
            Err(_) => continue,
        };

        frequencies.insert(
            x,
            match frequencies.get(&x) {
                None => 1,
                Some(freq) => freq + 1,
            },
        );
    }

    let mut entries: Vec<_> = frequencies.iter().collect();
    entries.sort_by_key(|(_id, freq)| **freq);

    let highest_entries = &entries[entries.len().saturating_sub(3)..];
    let lowest_entries = &entries[..3];

    let highest_product = highest_entries
        .iter()
        .fold(1, |acc, (id, _freq)| acc * i32::from(**id));
    let lowest_product = lowest_entries
        .iter()
        .fold(1, |acc, (id, _freq)| acc * i32::from(**id));

    println!("highest: {highest_product}");
    println!(" lowest: {lowest_product}");

    Ok(())
}

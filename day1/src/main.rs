use std::{cmp::Reverse, collections::HashMap, fs::File, path::Path};

/// Reads the CSV file
fn read_csv<P: AsRef<Path>>(filename: P) -> anyhow::Result<Vec<i32>> {
    let file = File::open(filename)?;
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(file);
    let mut numbers = Vec::new();
    for result in reader.records() {
        let record = result?;
        for field in record.iter() {
            let num: i32 = field.trim().parse()?;
            numbers.push(num);
        }
    }
    Ok(numbers)
}

fn most_common(numbers: &[i32], k: usize) -> Vec<(i32, usize)> {
    // collect occurences of numbers in the form number : count
    let mut occurrences: HashMap<i32, usize> = HashMap::new();

    for &number in numbers {
        *occurrences.entry(number).or_insert(0) += 1;
    }
    // ^^ get or create a key at `number`
    // increments through a deref or adds the key to the map

    // collect occurrences as a vector of tuples
    let mut sorted: Vec<_> = occurrences.into_iter().collect();
    sorted.sort_by_key(|f| Reverse(f.1)); // sort by the i32 number descending

    sorted.into_iter().take(k).collect() // take the top k numbers
}

fn least_common(numbers: &[i32], k: usize) -> Vec<(i32, usize)> {
    // collect occurences of numbers in the form number : count
    let mut occurrences: HashMap<i32, usize> = HashMap::new();

    for &number in numbers {
        *occurrences.entry(number).or_insert(0) += 1;
    }
    // ^^ get or create a key at `number`
    // increments through a deref or adds the key to the map

    // collect occurrences as a vector of tuples
    let mut sorted: Vec<_> = occurrences.into_iter().collect();
    sorted.sort_by_key(|f| f.1); // sort by the i32 number descending

    sorted.into_iter().take(k).collect() // take the bottom k numbers
}

fn main() {
    let numbers = read_csv("input.csv").unwrap();
    let common = most_common(&numbers, 3);
    let total: i32 = common.iter().map(|(number, _)| number).product(); // sum but multiply
    let uncommon = least_common(&numbers, 3);

    let total2: i32 = uncommon.iter().map(|(number, _)| number).product(); // sum but multiply

    println!("{total} {total2}");
}

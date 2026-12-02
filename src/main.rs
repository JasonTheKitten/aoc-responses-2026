use std::{collections::HashMap, fs::File, io::Read};

fn main() {
    let mut file = File::open("input.txt").expect("Can't open file!");
    let mut contents = String::new();
    file.read_to_string(&mut contents).expect("Unable to read to line.");

    let mut map_numbers = HashMap::<i32, i32>::new();
    for line in contents.lines().into_iter() {
        if !line.is_empty() {
            let num = line.parse().unwrap();
            *map_numbers.entry(num).or_insert(0) += 1;
        }
    }

    let mut numbers_vec: Vec<(&i32, &i32)> = map_numbers.iter().collect();
    numbers_vec.sort_by(|a, b| b.1.cmp(a.1));
    let i1 = numbers_vec[numbers_vec.len() - 1].0;
    let i2 = numbers_vec[numbers_vec.len() - 2].0;
    let i3 = numbers_vec[numbers_vec.len() - 3].0;

    println!("Result is {}", (i1 * i2 * i3));
}

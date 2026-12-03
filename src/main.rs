use std::{collections::HashMap, fs::File, io::Read};

fn main() {
    let mut file = File::open("input.txt").expect("Can't open file!");
    let mut contents = String::new();
    file.read_to_string(&mut contents).expect("Unable to read to line.");

    let mut sum = 0;
    let mut pos = 0;
    let line = contents.lines().next().expect("No input!");
    let pos_map = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);

    let mut map_letters = HashMap::<char, i32>::new();
    for ch in line.chars() {
        *map_letters.entry(ch).or_insert(0) += 1
    }

    let letter_order = ['r', 'v', 'b', 'g', 'y', 'o'];
    
    for ch in letter_order {
        let letter_num = *map_letters.get(&ch).unwrap_or(&0);
        if letter_num == 0 {
            continue;
        }

        let mapped_pos = pos_map[&ch];
        if mapped_pos == pos {
            sum += 6
        } else if mapped_pos < pos {
            sum += (6 - pos) + mapped_pos
        } else {
            sum += mapped_pos - pos
        }
        pos = mapped_pos;

        sum += 6 * (letter_num - 1);
    }

    println!("Result is {}", sum)
}

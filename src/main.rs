use std::{fs::File, io::Read};

const GRID_END: i32 = 140;

fn main() {
    let mut file = File::open("input.txt").expect("Can't open file!");
    let mut contents = String::new();
    file.read_to_string(&mut contents).expect("Unable to read to line.");

    let mut grid = [[false; 141]; 141];
    populate_grid(contents, &mut grid);

    let num_squares = count_squares(grid);

    println!("Result is {}", num_squares)
}

fn populate_grid(contents: String, grid: &mut [[bool; 141]; 141]) {
    let mut pop_y = 0;
    for line in contents.lines() {
        let mut pop_x = 0;
        for ch in line.chars() {
            grid[pop_y][pop_x] = ch == '#';
            pop_x += 1;
        }
        pop_y += 1;
    }
}

fn count_squares(grid: [[bool; 141]; 141]) -> i32 {
    let mut num_squares = 0;
    for y in 0..GRID_END {
        for x in 0..GRID_END {
            let max_l_x = GRID_END - x;
            let max_l_y = GRID_END - y;
            for adv_y in 0..=max_l_y {
                for adv_x in 1..=max_l_x {
                    if is_square(&grid, x, y, adv_x, adv_y) {
                        num_squares += 1;
                    }
                }
            }
        }
    }

    num_squares
}

fn is_square(grid: &[[bool; 141]; 141], x: i32, y: i32, adv_x: i32, adv_y: i32) -> bool {
    is_cell(grid, x, y)
    && is_cell(grid, x + adv_x, y + adv_y)
    && is_cell(grid, x + adv_x - adv_y, y + adv_y + adv_x)
    && is_cell(grid, x - adv_y, y + adv_x)
}

fn is_cell(grid: &[[bool; 141]; 141], x: i32, y: i32) -> bool {
    y >= 0 && y <= GRID_END
    && x >= 0 && x <= GRID_END
    && grid[y as usize][x as usize]
}

use std::collections::VecDeque;
use std::fs;

const UP: usize = 0;
const RIGHT: usize = 1;
const DOWN: usize = 2;
const LEFT: usize = 3;

fn mask_from_letter(letter: u8) -> [bool; 4] {
    // UP, RIGHT, DOWN, LEFT
    match letter as char {
        '.' => [true, true, true, true],
        '#' => [false, false, false, false],
        '|' => [true, false, true, false],
        '-' => [false, true, false, true],
        'F' => [false, true, true, false],
        '7' => [false, false, true, true],
        'L' => [true, true, false, false],
        'J' => [true, false, false, true],
        _ => panic!("Unknown letter: {}", letter)
    }
}

fn fill_letter_from_mask(mask: [bool; 4]) -> u8 {
    // UP, RIGHT, DOWN, LEFT
    (match mask {
        [true, true, true, true] => '.',
        [false, false, false, false] => '#',
        [true, false, true, false] => '|',
        [false, true, false, true] => '-',
        [false, true, true, false] => 'F',
        [false, false, true, true] => '7',
        [true, true, false, false] => 'L',
        [true, false, false, true] => 'J',
        _ => '.'
    }) as u8
}

fn iterate_letter(grid: &mut [[u8;200];200], row_idx: usize, col_idx: usize,
        queue: &mut VecDeque<(usize,usize)>){
    let initial = grid[row_idx][col_idx];
    if initial != '.' as u8 { return; }
    let neighbours: [u8;4] = [
        grid[row_idx - 1][col_idx],
        grid[row_idx][col_idx + 1],
        grid[row_idx + 1][col_idx],
        grid[row_idx][col_idx - 1]
    ];
    let mask: [bool;4] = [
        mask_from_letter(neighbours[0])[DOWN],
        mask_from_letter(neighbours[1])[LEFT],
        mask_from_letter(neighbours[2])[UP],
        mask_from_letter(neighbours[3])[RIGHT]
    ];
    println!("Mask {:?} at {} {}", mask, row_idx, col_idx);
    let mut replacement = fill_letter_from_mask(mask);

    if replacement == '.' as u8 {
        // '.' is overwritten if sides are filled with two connected non-'.'.
        let mut relaxed_mask = mask;
        for i in 0..4 {
            if neighbours[i] == '.' as u8 {
                relaxed_mask[i] = false;
            }
        }
        replacement = fill_letter_from_mask(relaxed_mask);
        if replacement == '#' as u8 { // Prevent trick from overriding '.' with '#'.
            return;
        }
    }

    grid[row_idx][col_idx] = replacement;

    if replacement != '.' as u8 {
        println!("'{}'->'{}' at {} {}", initial as char, replacement as char, row_idx, col_idx);
        queue.push_back((row_idx, col_idx));
    }
}

fn print_grid(grid: &[[u8;200];200], offset: usize, height: usize) {
    for row in grid[offset..height].iter() {
        for letter in row[offset..height].iter() {
            print!("{}", *letter as char);
        }
        println!();
    }
}

fn weight_letter(letter: u8) -> u64 {
    match letter as char {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0
    }
}

fn weight_grid(grid: &[[u8;200];200], height: usize) -> u64 {
    let mut sum: u64 = 0;
    for row_idx in 1..height {
        let row = &grid[row_idx];
        for letter_idx in 1..height {
            let letter = row[letter_idx];
            let factor = 1 + (row_idx - 1) as u64 + 1000 * (letter_idx - 1) as u64;
            let weight: u64 = factor * weight_letter(letter);
            // println!("'{}' -> {} at {} {}", letter as char, weight, row_idx - 1, letter_idx - 1);
            sum += weight;
        }
    }
    sum
}

pub fn day09_main() {
    let contents: String =
        if true {
            // fs::read_to_string("examples/day09_1.txt")
            fs::read_to_string("input/day09.txt")
                .expect("Should have been able to read the file")
        } else {
            std::io::read_to_string(std::io::stdin())
                .expect("Failed to read stdin")
        };

    let mut grid: [[u8;200];200] = [[0;200];200];

    grid[0] = ['#' as u8;200];
    let mut line_idx: usize = 1;
    for line in contents.lines() {
        let row = &mut grid[line_idx];
        row[0] = '#' as u8;
        let mut letter_idx: usize = 1;
        for letter in line.as_bytes().iter() {
            row[letter_idx] = *letter;
            letter_idx += 1;
        }
        row[letter_idx] = '#' as u8;
        line_idx += 1;
    }
    grid[line_idx] = ['#' as u8;200];

    print_grid(&grid, 0, line_idx + 1);

    let mut queue: VecDeque<(usize,usize)> = VecDeque::new();
    for row_idx in 1..line_idx {
        for col_idx in 1..line_idx { // assume square
            let old = grid[row_idx][col_idx];
            iterate_letter(&mut grid, row_idx, col_idx, &mut queue);
            let new = grid[row_idx][col_idx];
            println!("'{}'->'{}' at {} {}", old as char, new as char, row_idx, col_idx);
        }
    }

    loop {
        let item = queue.pop_front();
        if item.is_none() { break; }

        let (row_idx, col_idx) = item.unwrap();
        println!("Iterating ({},{})", row_idx, col_idx);
        iterate_letter(&mut grid, row_idx - 1, col_idx, &mut queue);
        iterate_letter(&mut grid, row_idx, col_idx + 1, &mut queue);
        iterate_letter(&mut grid, row_idx + 1, col_idx, &mut queue);
        iterate_letter(&mut grid, row_idx, col_idx - 1, &mut queue);
    }

    print_grid(&grid, 0, line_idx + 1);

    println!("Part 1: {}", weight_grid(&grid, line_idx));
}

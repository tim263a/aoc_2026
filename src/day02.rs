use std::fs;

fn index(c: char) -> u8 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        default => panic!("Unknown char: {}", c),
    }
}

fn distance(idx_1: u8, idx_2: u8) -> u8 {
    if idx_2 > idx_1 {
        idx_2 - idx_1
    } else {
        6 - (idx_1 - idx_2)
    }
}

pub fn day02_main() {
    let contents: String =
        if true {
            fs::read_to_string("input/day02.txt")
                .expect("Should have been able to read the file")
        } else {
            std::io::read_to_string(std::io::stdin())
                .expect("Failed to read stdin")
        };

    let mut prev: u8 = 0;
    let mut part1: u32 = 0;
    for c in contents.chars() {
        if c == '\n' {
            break;
        }

        let pos = index(c);
        part1 += distance(prev, pos) as u32;
        prev = pos;
    }

    println!("Part 1: {}", part1);
}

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
        if false {
            fs::read_to_string("input/day02.txt")
                .expect("Should have been able to read the file")
        } else {
            std::io::read_to_string(std::io::stdin())
                .expect("Failed to read stdin")
        };

    let mut pile: [u32; 6] = [0; 6];

    let mut prev: u8 = 0;
    let mut part1: u32 = 0;
    for c in contents.chars() {
        if c == '\n' {
            break;
        }

        let pos = index(c);
        pile[pos as usize] += 1;
        part1 += distance(prev, pos) as u32;
        prev = pos;
    }

    println!("Part 1: {}", part1);

    println!("{} {} {} {} {} {}", pile[0], pile[1], pile[2], pile[3], pile[4], pile[5]);

    let mut part2: u32 = 6 * pile[0]; // We start at 'r', no -1.
    pile[0] = 0;
    let mut pile_idx: isize = 0;
    loop {
        let next_pile_idx: isize = next_pile_idx(&pile, pile_idx);
        if next_pile_idx == -1 {
            break;
        }
        part2 += distance(pile_idx as u8, next_pile_idx as u8) as u32;
        part2 += 6 * (pile[next_pile_idx as usize] - 1); // -1 since we need to get there.
        pile[next_pile_idx as usize] = 0;
        pile_idx = next_pile_idx;
    }
    println!("Part 2: {}", part2);
}

fn next_pile_idx(pile: &[u32; 6], index: isize) -> isize {
    for i in 0..5 {
        let idx: isize = (6 + index - i) % 6;
        if pile[idx as usize] > 0 {
            return idx;
        }
    }
    -1
}

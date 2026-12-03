use std::fs;

fn is_corner(map: &Vec<Vec<char>>, x: usize, y: usize) -> u32 {
    if map[x][y] == '#' {
        1
    } else {
        0
    }
}

fn is_corner_checked(map: &Vec<Vec<char>>, x: isize, y: isize) -> bool {
    let length: isize = map[0].len() as isize;
    x >= 0 && y >= 0 && x < length && y < length && is_corner(map, x as usize, y as usize) == 1
}

pub fn day03_main() {
    let contents: String =
        if false {
            fs::read_to_string("input/day03.txt")
            // fs::read_to_string("examples/day03_1.txt")
            // fs::read_to_string("examples/day03_2_1.txt")
                .expect("Should have been able to read the file")
        } else {
            std::io::read_to_string(std::io::stdin())
                .expect("Failed to read stdin")
        };

    let mut lines: Vec<Vec<char>> = contents.lines().map(|line| line.chars().collect()).collect();
    let length = lines[0].len();
    println!("Length: {}", length);

    let mut squares = 0;
    for i in 0..length {
        for j in 0..length {
            let max_size = usize::min(length - i, length - j);
            for k in 1..max_size {
                let mut corners = 0;
                corners += is_corner(&lines, i, j);
                corners += is_corner(&lines, i + k, j);
                corners += is_corner(&lines, i, j + k);
                corners += is_corner(&lines, i + k, j + k);
                // println!("{} {} {} {}", i, j, i + k, j + k);
                if corners == 4 {
                    squares += 1;
                }
            }
        }
    }

    println!("Part1: {}", squares);

    let mut squares2 = squares;
    for i in 0..length as isize {
        for j in 0..length as isize {
            if is_corner(&lines, i as usize, j as usize) == 0 { continue; }

            for k in i+1..length as isize {
                for l in j+1..length as isize {
                    let dx = k - i;
                    let dy = l - j;

                    if  is_corner_checked(&lines, k, l) &&
                        is_corner_checked(&lines, k - dy, l + dx) &&
                        is_corner_checked(&lines, i - dy, j + dx) {
                        squares2 += 1;
                    }
                }
            }
        }
    }

    println!("Part2: {}", squares2);
}

use std::fs;

fn is_corner(map: &Vec<Vec<char>>, x: usize, y: usize) -> bool {
    map[x][y] == '#'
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
                if (is_corner(&lines, i, j) &&
                    is_corner(&lines, i + k, j) &&
                    is_corner(&lines, i, j + k) &&
                    is_corner(&lines, i + k, j + k))
                {
                    squares += 1;
                }
            }
        }
    }

    println!("Part1: {}", squares);

    let mut squares2 = squares;
    for i in 0..length {
        for j in 0..length {
            if !is_corner(&lines, i, j) { continue; }

            for k in i+1..length {
                for l in j+1..length {
                    let dx = k - i;
                    let dy = l - j;

                    if ((l + dx >= length) ||
                        (j + dx >= length) ||
                        (k < dy) ||
                        (i < dy))
                    {
                        continue;
                    }

                    if (is_corner(&lines, k, l) &&
                        is_corner(&lines, k - dy, l + dx) &&
                        is_corner(&lines, i - dy, j + dx))
                    {
                        squares2 += 1;
                    }
                }
            }
        }
    }

    println!("Part2: {}", squares2);
}

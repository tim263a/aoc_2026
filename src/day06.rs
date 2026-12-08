use std::fs;
use std::ops::Index;
use std::path::Iter;

fn add_link(map: &mut Vec<[u16;4]>, source_id: usize, target_id: u16) {
    let entry: &mut [u16;4] = &mut map[source_id];
    let mut idx: usize = 0;
    loop {
        let val = entry[idx];
        if val == target_id { return }
        if val == 0 { break; }
        idx += 1;
    }
    entry[idx] = target_id;
}

fn has_n_neighbors(map: &Vec<[u16;4]>, id: usize, n: usize) -> bool {
    map[id][n - 1] != 0 && map[id][n] == 0
}

fn links_n_min(links: &[u16;4], n: usize) -> bool {
    links[n - 1] != 0
}

fn links_n_max(links: &[u16;4], n: usize) -> bool {
    links[n] == 0
}

fn links_n_exact(links: &[u16;4], n: usize) -> bool {
    links_n_min(links, n) && links_n_max(links, n)
}

/*
fn non_zeros(map: Vec<[u16;4]>, idx: usize) -> impl Iterator<Item=u16> {
    let x = map[];
    map[idx].iter().filter(|x| { **x != 0 })
}
*/

const WIDTH: usize = 41;

pub fn day06_main() {
    let contents: String =
        if true {
            fs::read_to_string("input/day06.txt")
                .expect("Should have been able to read the file")
        } else {
            std::io::read_to_string(std::io::stdin())
                .expect("Failed to read stdin")
        };

    // <SOURCE_ID>-<ID1>,<ID2>,...

    // ID | ID0 ID1 ID2 ID3

    let mut links: Vec<[u16;4]> = Vec::new();
    links.resize(2027, [0;4]);
    for line in contents.lines() {
        let i_split: usize = line.find('-').expect("'-' not found");
        let split = line.split_at(i_split);
        let source_id: u16 = split.0.parse::<u16>().expect("Invalid source id");
        let target_split = split.1[1..].split(',');
        for target in target_split {
            let target_id = target.parse::<u16>().expect("Invalid target id");

            add_link(&mut links, source_id as usize, target_id);
            add_link(&mut links, target_id as usize, source_id);
        }
    }

    let mut map: [[u16;WIDTH];WIDTH] = [[0;WIDTH];WIDTH];

    // Find first corner - does not matter which.
    let mut last: u16 = 0;
    let mut current: u16 = 0;
    for idx in 0..links.len() {
        let entry = &links[idx];
        if links_n_exact(&entry, 2) {
            map[0][0] = idx as u16;
            map[0][1] = entry[0];
            map[1][0] = entry[1];

            last = idx as u16;
            current = entry[0]; // row[1], entry to continue search on.
            break;
        }
    }
    println!("Corner: {}", map[0][0]);

    // Follow edge, fill first and second row.
    for col_idx in 1..WIDTH-1 { // First two already set.
        let entry = links[current as usize];
        // println!("{:4} {:4} | {:4} {:4} {:4} {:4}", last, current, entry[0], entry[1], entry[2], entry[3]);
        let mut next: u16 = 0;
        for candidate in entry {
            if candidate == last || candidate == 0 { continue; }
            if links[candidate as usize][3] != 0 {
                map[1][col_idx] = candidate as u16; // In field.
            } else {
                map[0][col_idx + 1] = candidate as u16; // Continues edge.
                next = candidate;
            }
        }
        last = current;
        current = next;
    }
    for candidate in links[current as usize] {
        // println!("{:4} {:4} | {:4}", last, current, candidate);
        if candidate != 0 && candidate != last { // No continuation of edge.
            map[1][WIDTH - 1] = candidate as u16;
        }
    }

    // for i in 0..WIDTH {
        // println!("{} {:4} {:4}", i, map[0][i], map[1][i]);
    // }

    let mut next_row_idx = 2;
    while next_row_idx < WIDTH {
        // Continue edge.
        for candidate in links[map[next_row_idx][0] as usize] {
            if candidate == 0 { continue; }
            if candidate == map[next_row_idx - 1][0] { continue; } // prev entry.

            let c_links = links[candidate as usize];
            if next_row_idx == WIDTH - 1 {
                /*
                if links_n_exact(c_links,3) { // 3 links
                    map[1][next_row_idx] = candidate as u16;
                }
                */
            } else {
                if c_links[3] != 0 {
                    map[1][next_row_idx] = candidate as u16;
                } else if c_links[2] == 0 {
                    map[0][next_row_idx + 1] = candidate as u16;
                }
            }
        }
    }
}

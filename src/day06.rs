use std::fs;
use std::ops::Index;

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

    let mut corner_id = 0;
    let mut last: usize = 0;
    let mut current: usize = 0;
    for idx in 0..links.len() {
        let entry = &links[idx];
        if entry[0] != 0 && entry[2] == 0 {
            corner_id = idx;
            last = idx;
            current = entry[0] as usize;
            break;
        }
    }
    println!("Corner: {}", corner_id);

    let mut chain: Vec<u16> = Vec::new();
    chain.push(corner_id as u16);
    chain.push(current as u16);
    loop {
        let entry = links[current];
        // println!("{} -> {} {} {} {}", current, entry[0], entry[1], entry[2], entry[3]);
        if entry[2] == 0 {
            break;
        }
        for candidate in entry {
            if candidate == last as u16 { continue; }
            if links[candidate as usize][3] != 0 { continue; }

            last = current;
            current = candidate as usize;
            break;
        }
        chain.push(current as u16);
    }

    for e in chain.iter().copied() {
        println!("{}", e);
    }

    println!("Edge Length: {} between {} - {}", chain.len(), chain[0], chain[chain.len() - 1]);



    //
    //        l            c                r
    //       n_l          n_c              n_r
    //                     .

    let middle_idx = chain.len() / 2;
    let mut p_c = 0;
    let mut l = chain[middle_idx - 1];
    let mut c = chain[middle_idx];
    let mut r = chain[middle_idx + 1];


    let mut chain_to_mid: Vec<u16> = Vec::new();
    let mut distance = 0;
    while distance < middle_idx + 1 {
        println!("{:4} {:4} {:4}", l, c, r);

        let mut n_c: u16 = 0; // next position of center point
        let c_entry = &links[c as usize];
        println!("c_entry: {:4} {:4} {:4} {:4}", c_entry[0], c_entry[1], c_entry[2], c_entry[3]);
        for i in 0..4 {
            if c_entry[i] == l { continue; }
            if c_entry[i] == r { continue; }
            if c_entry[i] == p_c { continue; }

            n_c = c_entry[i] as u16;
            break;
        }
        println!("n_c: {:4}", n_c);

        // Advance l and r: Search neighbors of n_c that are neighbors of l, r.
        let mut n_l: u16 = 0;
        let mut n_r: u16 = 0;
        let n_c_entry = links[n_c as usize];
        for n_c_n in n_c_entry { // Candidates for l, r.
            if n_c_n == c { continue; } // Don't go back.
            let n_c_n_entry: [u16;4] = links[n_c_n as usize];
            println!("Looking for {:4}, {:4} in {:4} {:4} {:4} {:4}", l, r, n_c_n_entry[0], n_c_n_entry[1], n_c_n_entry[2], n_c_n_entry[3]);
            if n_c_n_entry.contains(&l) {
                n_l = n_c_n;
            } else if n_c_n_entry.contains(&r) {
                n_r = n_c_n;
            } else {
                // Don't go too far yet.
            }
        }

        chain_to_mid.push(c);

        p_c = c;
        l = n_l;
        c = n_c;
        r = n_r;
        distance += 1;
    }

    println!("Part1: {}", chain_to_mid[middle_idx]);
}

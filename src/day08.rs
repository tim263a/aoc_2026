use std::fs;
fn iterate(password: &mut Vec<u8>, n: usize) {
    // println!(">>> {:3} {:?}", n, String::from_utf8_lossy(&password));
    for i in (n-1..n+n-1).rev() {
        // println!("{}", i);
        password.push(password[i]);
    }
    // println!("<<< {:3} {:?}", n, String::from_utf8_lossy(&password));
}

fn sum_formula(n: usize) -> usize {
    (n * (n + 1)) / 2
}

#[test]
fn test_sum_formula() {
    assert_eq!(sum_formula(1), 1);
    assert_eq!(sum_formula(2), 3);
    assert_eq!(sum_formula(3), 6);
    assert_eq!(sum_formula(4), 10);
}

fn inv_sum_formula(sum: usize) -> f32 {
    (((8 * sum + 1) as f32).sqrt() - 1.0) / 2.0
}

#[test]
fn test_inv_sum_formula() {
    assert_eq!(inv_sum_formula(1), 1.0);
    assert_eq!(inv_sum_formula(3), 2.0);
    assert_eq!(inv_sum_formula(6), 3.0);
    assert_eq!(inv_sum_formula(10), 4.0);
}

fn find_letter(seed: &str, idx: usize) -> u8 {
    // println!("\n\n\nQuery: {} {}", seed, idx);
    let seed_length = seed.len();

    let mut pos: usize = idx; // 1-based
    while pos > seed_length {
        let f_segment: f32 = inv_sum_formula(pos - seed_length);
        let i_segment = f_segment.ceil() as usize - 1; // 0-based index of segment

        // println!("Pos: {} Segment: {} SeedLen: {}", pos, i_segment, seed_length);

        // Range [segment_start, segment_end) of 0-based indices within segment.
        let segment_start = sum_formula(i_segment);
        let segment_end = sum_formula(i_segment + 1) - 1;
        // println!("Segment Start: {}", segment_start);
        // println!("Segment End: {}", segment_end);

        // 0-based position within segment.
        let pos_in_segment = (pos - 1) - seed_length - segment_start;
        // println!("Pos in Segment: {}", pos_in_segment);

        // 0-based origin of first letter in segment.
        let segment_offset = 2 * i_segment + 1;
        // Result of calculation, 0-based.
        let origin_pos = segment_offset - pos_in_segment - 1;
        // println!("Segment offset: {}", segment_offset);
        // println!("Origin Position: {}", origin_pos);

        pos = origin_pos + 1;
    }

    let c = seed.chars().nth(pos - 1).unwrap() as u8;
    // println!("Query Result: {}", c as char);
    c
}

#[test]
fn test_find_letter() {
    // Index: 1 2 3   4   5 6   7 8 9
    // Value: 1 2 3 | 1 | 3 2 | 3 1 3 | ...
    assert_eq!(find_letter("123", 1) as char, '1');
    assert_eq!(find_letter("123", 3) as char, '3');
    assert_eq!(find_letter("123", 4) as char, '1');
    assert_eq!(find_letter("123", 5) as char, '3');
    assert_eq!(find_letter("123", 6) as char, '2');
    assert_eq!(find_letter("123", 7) as char, '3');
    assert_eq!(find_letter("123", 8) as char, '1');
    assert_eq!(find_letter("123", 9) as char, '3');
}

pub fn day08_main() {
    let contents: String =
        if false {
            // fs::read_to_string("examples/day08_1.txt")
            fs::read_to_string("input/day08.txt")
                .expect("Should have been able to read the file")
        } else {
            std::io::read_to_string(std::io::stdin())
                .expect("Failed to read stdin")
        };

    let lines: Vec<&str> = contents.lines().collect();

    let seed: &str = &lines[0]["Seed: ".len()..];
    let pw_start: usize = usize::from_ascii_bytes(&lines[1]["Password start: ".len()..]).unwrap();
    let pw_length: usize = usize::from_ascii_bytes(&lines[2]["Password length: ".len()..]).unwrap();
    let pw_end = pw_start + pw_length;

    // println!("Seed: {}", seed);
    // println!("Start: {}", pw_start);
    // println!("End: {}", pw_end);

    let mut password: Vec<u8> = Vec::from(seed.as_bytes());
    let mut n: usize = 1;
    while password.len() < pw_end {
        iterate(&mut password, n);
        n += 1;
    }
    // println!("Password Length {} after {} iterations", password.len(), pw_end);
    // println!("Password: {}", String::from_utf8_lossy(&password));
    println!("Part 1: {}", String::from_utf8_lossy(&password[pw_start-1..pw_end-1]));

    let pw_start_2 = pw_start + 100000000000000;
    let password: Vec<u8> = Vec::from_fn(pw_length, |idx| find_letter(seed, idx + pw_start_2));
    println!("Part 2: {}", String::from_utf8_lossy(&password));
}

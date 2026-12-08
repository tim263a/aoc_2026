use std::fs;
fn iterate(password: &mut Vec<u8>, n: usize) {
    println!(">>> {:3} {:?}", n, String::from_utf8_lossy(&password));
    for i in (n-1..n+n-1).rev() {
        println!("{}", i);
        password.push(password[i]);
    }
    println!("<<< {:3} {:?}", n, String::from_utf8_lossy(&password));
}

pub fn day08_main() {
    let contents: String =
        if true {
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

    println!("Seed: {}", seed);
    println!("Start: {}", pw_start);
    println!("End: {}", pw_end);

    let mut password: Vec<u8> = Vec::from(seed.as_bytes());
    let mut n: usize = 1;
    while password.len() < pw_end {
        iterate(&mut password, n);
        n += 1;
    }
    println!("Password Length {} after {} iterations", password.len(), pw_end);
    println!("Password: {}", String::from_utf8_lossy(&password));
    println!("Part 1: {}", String::from_utf8_lossy(&password[pw_start-1..pw_end-1]));
}

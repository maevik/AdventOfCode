use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let pattern = ['r', 'o', 'y', 'g', 'b', 'v'];
    let priority = ['r', 'v', 'b', 'g', 'y', 'o'];

    let input = fs::read_to_string("input.txt")?;

    // let program: Vec<char> = input.chars().filter(|c| !c.is_whitespace()).collect();

    let mut program: Vec<char> = input.chars().filter(|c| !c.is_whitespace()).collect();
    program.sort_by_key(|c| {
        priority
            .iter()
            .position(|p| p == c)
            .unwrap_or(priority.len())
    });

    let mut ptr: usize = 0;
    let mut dist: usize = 0;

    for i in &program {
        loop {
            ptr = (ptr + 1) % pattern.len();
            dist += 1;

            if pattern[ptr] == *i {
                break;
            }
        }
    }

    println!("distance: {}", dist);

    Ok(())
}

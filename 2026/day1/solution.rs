use std::fs;
use std::io;

fn main() {
    let input = fs::read_to_string("input.txt")?;

    let nums: Vec<i32> = input
        .split_whitespace()
        .map(|n| n.parse::<i32>().unwrap())
        .collect();

    let mut matched: Vec<i32> = nums.iter().copied().collect();

    matched.sort_unstable();
    matched.dedup();
    // matched.sort_by_key(|n| std::cmp::Reverse(nums.iter().filter(|x| *x == n).count() <= 3));
    matched.sort_by_key(|n| nums.iter().filter(|x| *x == n).count());
    matched.truncate(3);

    let result: i32 = matched.iter().product();

    println!("{}", result);

    Ok(())
}

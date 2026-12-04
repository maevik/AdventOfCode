use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let input = fs::read_to_string("input.txt")?;
    let input = input.replace("\n", ""); // magic

    let mut instructions: Vec<i32> = vec![];

    for barcode in input.lines() {
        let bytes = barcode.as_bytes();

        if bytes.iter().all(|&b| b == b'?') {
            instructions.push(1);
            continue;
        }

        for size in 1..=bytes.len() {
            let mut valid_pattern = true;

            for offset in 0..size {
                let mut column = bytes
                    .iter()
                    .skip(offset)
                    .step_by(size)
                    .filter(|&&b| b != b'?');

                let mut identical = true;

                if let Some(&first) = column.next() {
                    for &b in column {
                        if b != first {
                            identical = false;
                            break;
                        }
                    }

                    if !identical {
                        valid_pattern = false;
                        break;
                    }
                }
            }

            if valid_pattern {
                instructions.push(size as i32);
                break;
            }
        }
    }

    // println!("instructions: {:?}", instructions);

    let result: i32 = instructions.iter().sum();

    println!("result: {}", result);

    Ok(())
}

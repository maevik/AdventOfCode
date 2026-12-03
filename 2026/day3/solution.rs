use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let input = fs::read_to_string("input.txt")?;

    let map: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let map_height = map.len();
    let map_width = map.first().map_or(0, |row| row.len());

    let mut square_count = 0;

    // for (y, row) in map.iter().enumerate() {
    //     for (x, cell) in row.iter().enumerate() {
    //         if *cell != '#' {
    //             continue;
    //         }
    //
    //         let max_size = (map_width - x - 1).min(map_height - y - 1);
    //
    //         for size in 1..=max_size {
    //             if map[y][x + size] == '#'
    //                 && map[y + size][x] == '#'
    //                 && map[y + size][x + size] == '#'
    //             {
    //                 square_count += 1;
    //             }
    //         }
    //     }
    // }

    for (y, row) in map.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            if *cell != '#' {
                continue;
            }

            for by in y..map_height {
                for bx in (x + 1)..map_width {
                    if map[by][bx] != '#' {
                        continue;
                    }

                    let dx = bx - x;
                    let dy = by - y;

                    if dy > x || by + dx >= map_height {
                        continue;
                    }

                    let cx = x - dy;
                    let cy = y + dx;

                    let dx_pos = bx - dy;
                    let dy_pos = by + dx;

                    if map[cy][cx] == '#' && map[dy_pos][dx_pos] == '#' {
                        square_count += 1;
                    }
                }
            }
        }
    }

    println!("squares: {}", square_count);

    Ok(())
}

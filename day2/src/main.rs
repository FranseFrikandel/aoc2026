use std::{fs::read_to_string, time::Instant};

// roygbv
// 012345

fn main() {
    let timer = Instant::now();

    // Current position
    let mut cur_pos: i32 = 0;
    let mut cur_pos_max_len: i32 = 0;
    let mut available_program_points: [usize; 6] = [0; 6];

    for line in read_to_string("input.txt").unwrap().lines() {
        for char in line.chars() {
            let next_wp: i32 = match char {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => -1,
            };
            if next_wp == -1 {
                continue;
            }

            // Cast to usize is safe since next_wp is bounded to be between 0 and 5
            available_program_points[next_wp as usize] += 1;

            let cur_pos_rel = cur_pos % 6; // Current position relative to the start of the roygbv sequence
            let mut jump = next_wp - cur_pos_rel;
            if jump <= 0 {
                jump = (6 - cur_pos_rel) + next_wp
            }

            cur_pos += jump;
        }
    }

    while available_program_points.iter().sum::<usize>() > 0 {
        let cur_pos_rel = cur_pos_max_len % 6;
        for i in 0..5 {
            let mut next_prog_point = cur_pos_rel - i;
            // Wrap -1 to +5 for next programmed point.
            if next_prog_point < 0 {
                next_prog_point = 6 + next_prog_point;
            }

            if available_program_points[next_prog_point as usize] > 0 {
                available_program_points[next_prog_point as usize] -= 1;
                cur_pos_max_len += (6 - i);
                break;
            }
        }
    }

    println!("Final position: {}", cur_pos);
    println!("Final position with changed program: {}", cur_pos_max_len);
    println!("Total runtime: {:.3?}", timer.elapsed());
}

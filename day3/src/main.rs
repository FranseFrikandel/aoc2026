use std::{
    cmp::{max, min},
    fs::read_to_string,
    time::Instant,
};

fn main() {
    let timer = Instant::now();

    let input = read_to_string("input.txt").unwrap();

    // Determine the required size of vectors (oversizing only somewhat slows
    // down compute, so extra spaces/empty lines don't really matter)
    let mut i = 0;
    let mut j = 0;
    for line in input.lines() {
        i = max(line.len(), i);
        j += 1;
    }

    let mut tree_map = vec![vec![false; i]; j];

    // Place trees
    for (y, line) in input.lines().enumerate() {
        for (x, char) in line.chars().enumerate() {
            if char == '#' {
                tree_map[y][x] = true
            }
        }
    }

    let mut squares = 0;
    let mut squares_aligned = 0;

    for y in 0..j {
        for x in 0..i {
            if tree_map[y][x] == true {
                squares_aligned += find_squares_aligned(&tree_map, x, y, i, j);
                squares += find_squares(&tree_map, x, y, i, j);
            }
        }
    }

    println!("Total aligned squares found: {}", squares_aligned);
    println!("Total squares found: {}", squares);
    println!("Total runtime: {:.3?}", timer.elapsed());
}

fn find_squares_aligned(
    map: &Vec<Vec<bool>>,
    x: usize,
    y: usize,
    map_size_x: usize,
    map_size_y: usize,
) -> usize {
    let mut squares = 0;
    let search_space = min(map_size_x - x, map_size_y - y);
    for i in 1..search_space {
        let tree_1 = map[y][x + i];
        let tree_2 = map[y + i][x];
        let tree_3 = map[y + i][x + i];
        if tree_1 && tree_2 && tree_3 {
            squares += 1;
        }
    }
    return squares;
}

fn find_squares(
    map: &Vec<Vec<bool>>,
    x: usize,
    y: usize,
    map_size_x: usize,
    map_size_y: usize,
) -> usize {
    let mut squares = 0;
    let search_space = min(map_size_x - x, map_size_y - y);
    for i in 1..search_space {
        let search_space_ccw = max(1, min(y + 1, map_size_x - x - i));
        for j in 0..search_space_ccw {
            let tree_1 = map[y - j][x + i];
            let tree_2 = map[y + i][x + j];
            let tree_3 = map[y + i - j][x + i + j];
            if tree_1 && tree_2 && tree_3 {
                squares += 1;
            }
        }
        // Searching CW too causes duplicates, and shouldn't be necessary?
        // let search_space_cw = min(map_size_y - y - i, x + 1);
        // for j in 1..search_space_cw {
        //     let tree_1 = map[y + j][x + i];
        //     let tree_2 = map[y + i][x - j];
        //     let tree_3 = map[y + i + j][x + i - j];
        //     if tree_1 && tree_2 && tree_3 {
        //         squares += 1;
        //         println!("Square found CW");
        //         println!("{} {}", x, y);
        //     }
        // }
    }
    return squares;
}

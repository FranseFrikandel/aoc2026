use std::fs::read_to_string;
use std::time::Instant;

fn main() {
    let timer: Instant = Instant::now();
    let mut id_hits: [usize; 1000] = [0; 1000]; // id is never >1000, so an array of len 1000 is sufficient

    for line in read_to_string("input.txt").unwrap().lines() {
        add_to_arr(&mut id_hits, line);
    }

    let mut id_sort: Vec<usize> = (0..1000).collect();
    id_sort.sort_by(|&a, &b| id_hits[b].cmp(&id_hits[a]));

    // Remove all IDs that have 0 occurances from the sorted vector
    for (i, &a) in id_sort.iter().enumerate() {
        if id_hits[a] == 0 {
            id_sort.truncate(i);
            break;
        }
    }

    let mut id_sort_rev = id_sort.iter().rev();

    let com_mult: usize = id_sort[0] * id_sort[1] * id_sort[2];
    let uncom_mult: usize = id_sort_rev.next().expect("Error iterator")
        * id_sort_rev.next().expect("Error iterator")
        * id_sort_rev.next().expect("Error iterator");

    // println!("{:?}", id_sort);
    println!("Multiple of 3 most common IDs: {:?}", com_mult);
    println!("Multiple of 3 least common IDs: {:?}", uncom_mult);
    println!("Total runtime: {:.3?}", timer.elapsed());
}

fn add_to_arr(arr: &mut [usize; 1000], line: &str) {
    let number = match line.parse::<usize>() {
        Ok(number) => number,
        Err(_) => return,
    };

    arr[number] += 1;
    return;
}

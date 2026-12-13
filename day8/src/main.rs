use std::time::Instant;

fn main() {
    let timer = Instant::now();

    

    println!("Total runtime: {:.3?}", timer.elapsed());
}

use csv::Writer;
use rand::prelude::*; // Prélude nécessaire pour rng(), random_range(), SliceRandom, etc.
use std::error::Error;
use std::fs::File;

fn main() -> Result<(), Box<dyn Error>> {
    const N: usize = 1_000_000;

    let file = File::create("bigdata.csv")?;
    let mut wtr = Writer::from_writer(file);

    // Write CSV header
    wtr.write_record(&["id", "value", "category"])?;

    let mut rng = rand::rng(); // New function replacing thread_rng()
    let categories = ["A", "B", "C", "D"];

    for i in 0..N {
        let value: f64 = rng.random_range(0.0..1000.0); // Correct for rand 0.9.2
        let category = categories.choose(&mut rng).unwrap(); // choose() via IndexedRandom
        wtr.write_record(&[i.to_string(), value.to_string(), category.to_string()])?;
    }

    wtr.flush()?;
    println!("Finished writing bigdata.csv");
    Ok(())
}

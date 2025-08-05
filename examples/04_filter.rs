use polars::prelude::*;
use std::time::Instant;

fn main() -> PolarsResult<()> {
    // Read CSV using CsvReadOptions with file path
    let df = CsvReadOptions::default().with_has_header(true).try_into_reader_with_file_path(Some("bigdata.csv".into()))?.finish()?;

    let now = Instant::now();
    let filtered = df.lazy().filter(col("value").gt(lit(500.0))).collect()?;
    println!("Time for filtering : {:.2?}", now.elapsed());

    println!("{filtered}");

    Ok(())
}

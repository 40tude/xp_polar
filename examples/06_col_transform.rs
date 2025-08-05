use polars::prelude::*;
use std::time::Instant;

fn main() -> PolarsResult<()> {
    // Read CSV using CsvReadOptions with file path
    let df = CsvReadOptions::default().with_has_header(true).try_into_reader_with_file_path(Some("bigdata.csv".into()))?.finish()?;

    let now = Instant::now();
    let transformed = df.lazy().with_columns([col("value").pow(2.0).alias("value_squared")]).collect()?;
    println!("Time for transforming : {:.2?}", now.elapsed());

    println!("{transformed}");

    Ok(())
}

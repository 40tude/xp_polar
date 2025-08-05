use polars::prelude::*;
use std::time::Instant;

fn main() -> PolarsResult<()> {
    // Read CSV using CsvReadOptions with file path
    let df = CsvReadOptions::default().with_has_header(true).try_into_reader_with_file_path(Some("bigdata.csv".into()))?.finish()?;

    let now = Instant::now();
    let grouped = df
        .lazy()
        .group_by([col("category")])
        .agg([col("value").mean().alias("mean"), col("value").sum().alias("sum")])
        .collect()?;
    println!("Time for grouping : {:.2?}", now.elapsed());

    println!("{grouped}");

    Ok(())
}

use polars::prelude::*;
use std::time::Instant;

fn main() -> PolarsResult<()> {
    let now = Instant::now();
    let df = CsvReadOptions::default().with_has_header(true).try_into_reader_with_file_path(Some("bigdata.csv".into()))?.finish()?;
    println!("Time for reading : {:.2?}", now.elapsed());

    println!("{df}");
    Ok(())
}

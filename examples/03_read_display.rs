use polars::prelude::*;
use std::time::Instant;

fn main() -> PolarsResult<()> {
    let now = Instant::now();
    // Read CSV using CsvReadOptions with file path
    let df = CsvReadOptions::default().with_has_header(true).try_into_reader_with_file_path(Some("bigdata.csv".into()))?.finish()?;
    println!("Time for reading : {:.2?}", now.elapsed());

    // Print the column names (header)
    println!("Header: {:?}", df.get_column_names());

    // Print the first row, if it exists
    match df.get_row(0) {
        Ok(row) => println!("First row: {:?}", row),
        Err(e) => println!("Could not read first row: {}", e),
    }

    Ok(())
}

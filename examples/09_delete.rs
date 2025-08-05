use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let path = "bigdata.csv";

    if fs::metadata(path).is_ok() {
        fs::remove_file(path)?;
        println!("File {path} deleted successfully.");
    } else {
        println!("File {path} does not exist.");
    }

    Ok(())
}

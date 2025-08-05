https://docs.pola.rs/
https://medium.com/@msalinas92/%EF%B8%8F-rust-vs-python-a-performance-showdown-between-pandas-and-polars-0a3099e8e96f


```
cargo add csv
cargo add rand
cargo add polars --features "csv,lazy"           # issue with ndjson ???
cargo build --example 01_generate
cargo run --example 01_generate
cargo run --release --example 04_filter
```

```powershell
Remove-Item .\bigdata.csv
```



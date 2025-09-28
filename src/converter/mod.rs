use std::fs::{self, File};
use std::io::{BufReader, Write};
use csv::Reader;
use serde_json::Value;
use crate::config::AppConfig;

pub fn convert_csv_to_sql(cfg: &AppConfig) {
    fs::create_dir_all(&cfg.output_dir).expect("Failed to create output directory");
    let mut rdr = Reader::from_path(&cfg.input_csv).expect("Failed to open CSV file");
    for (i, result) in rdr.records().enumerate() {
        match result {
            Ok(record) => {
                if record.len() != 2 {
                    eprintln!("Warning: Row {} has {} columns, expected 2. Skipping. Row: {:?}", i + 1, record.len(), record);
                    continue;
                }
                let name = &record[0];
                let json_entry: Value = match serde_json::from_str(&record[1]) {
                    Ok(val) => val,
                    Err(e) => {
                        eprintln!("Warning: Invalid JSON in row {}: {}. Skipping.", i + 1, e);
                        continue;
                    }
                };
                let sql = format!(
                    "INSERT INTO {}.{} (name, data) VALUES ('{}', '{}');\n",
                    cfg.db.schema,
                    cfg.db.table,
                    name,
                    json_entry
                );
                let file_path = format!("{}/{}.sql", cfg.output_dir, name);
                let mut file = File::create(&file_path).expect("Failed to create SQL file");
                file.write_all(sql.as_bytes()).expect("Failed to write SQL file");
            }
            Err(e) => {
                eprintln!("Warning: Failed to read CSV record at row {}: {}. Skipping.", i + 1, e);
                continue;
            }
        }
    }
}

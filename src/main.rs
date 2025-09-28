mod config;
mod converter;

fn main() {
    let cfg = config::read_config("config.yaml");
    converter::convert_csv_to_sql(&cfg);
    println!("Conversion complete. SQL files are in {}", cfg.output_dir);
}

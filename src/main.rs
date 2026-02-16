mod constants;
mod file_factories;
mod params;
mod parsers;
mod rng;

use std::collections::VecDeque;

use constants::{DEFAULT_FILE_SIZE, DEFAULT_MEMORY_UNIT};
use params::{AllowedParams, FileConfig, FileExtensions};
use std::env;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut queue = VecDeque::from(args);
    let _ = queue.pop_front();

    let raw_file_path: String = match queue.pop_front() {
        Some(path) => path,
        None => panic!("The path to the file is not present!"),
    };

    let file_path: PathBuf = parsers::parse_file_path(&raw_file_path.as_str());
    let file_extension: FileExtensions = parsers::parse_file_extension(&file_path);

    let mut file_config: FileConfig = FileConfig::create_default(
        DEFAULT_FILE_SIZE,
        DEFAULT_MEMORY_UNIT,
        file_path,
        file_extension,
    );

    let config_updates: Vec<AllowedParams> = parsers::parse_params(queue);
    file_config = file_config.update_config(config_updates);
    dbg!(&file_config);
    file_config.create_file();
}

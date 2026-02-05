use std::fs::File;
use std::path::PathBuf;

use crate::params::FileConfig;

pub trait FileFactory {
    fn create(&self, config: FileConfig) -> File {
        if let Ok(file) = File::create(&config.path) {
            file
        } else {
            panic!("File not created")
        }
    }
}

pub struct TxtFactory {}

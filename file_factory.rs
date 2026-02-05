use std::fs::File;
pub mod file_factory;

pub trait FileFactory {
    fn create(&self) -> File {}
}

pub struct TxtFile {}

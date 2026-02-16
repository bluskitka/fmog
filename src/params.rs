use crate::rng::Rng;
use std::fs;
use std::fs::File;
use std::path::PathBuf;
use std::str::FromStr;

pub type MaxFileSizeType = u32;

#[derive(Debug)]
pub struct ParseError;

#[derive(Debug)]
pub enum FileExtensions {
    TXT,
    JSON,
    CSV,
    XLS,
    BIN,
    PNG,
    JPEG,
    WEBP,
}

impl FromStr for FileExtensions {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "txt" => Ok(FileExtensions::TXT),
            "json" => Ok(FileExtensions::JSON),
            "csv" => Ok(FileExtensions::CSV),
            "xls" => Ok(FileExtensions::XLS),
            "bin" => Ok(FileExtensions::BIN),
            "png" => Ok(FileExtensions::PNG),
            "jpeg" => Ok(FileExtensions::JPEG),
            "webp" => Ok(FileExtensions::WEBP),
            _ => Err(ParseError),
        }
    }
}
#[derive(Debug, PartialEq, Eq, Hash)]
pub enum MemoryUnit {
    B,
    K,
    M,
    G,
}

impl FromStr for MemoryUnit {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "B" => Ok(MemoryUnit::B),
            "K" => Ok(MemoryUnit::K),
            "M" => Ok(MemoryUnit::M),
            "G" => Ok(MemoryUnit::G),
            _ => Err(ParseError),
        }
    }
}

#[derive(Debug)]
pub enum AllowedParams {
    Size(MaxFileSizeType),
    MemoryUnit(MemoryUnit),
    Path(PathBuf),
    Extensions(FileExtensions),
}

#[derive(Debug)]
pub struct FileConfig {
    size: MaxFileSizeType,
    memory_unit: MemoryUnit,
    pub path: PathBuf,
    extension: FileExtensions,
}

impl FileConfig {
    pub fn create_default(
        size: MaxFileSizeType,
        memory_unit: MemoryUnit,
        path: PathBuf,
        extension: FileExtensions,
    ) -> Self {
        Self {
            size,
            memory_unit,
            path,
            extension,
        }
    }

    fn set_memory_unit(&mut self, memory_unit: MemoryUnit) {
        self.memory_unit = memory_unit
    }

    fn set_size(&mut self, size: MaxFileSizeType) {
        self.size = size
    }

    fn set_path(&mut self, path: PathBuf) {
        self.path = path
    }

    fn set_extension(&mut self, extension: FileExtensions) {
        self.extension = extension
    }

    pub fn update_config(mut self, config_updates: Vec<AllowedParams>) -> Self {
        for update in config_updates {
            match update {
                AllowedParams::Size(size) => self.set_size(size),
                AllowedParams::MemoryUnit(unit) => self.set_memory_unit(unit),
                AllowedParams::Path(path) => self.set_path(path),
                AllowedParams::Extensions(extension) => self.set_extension(extension),
            };
        }
        self
    }

    pub fn create_file(&self) -> std::io::Result<()> {
        fs::write(&self.path, self.generate_sequence())?;
        Ok(())
    }

    fn generate_sequence(&self) -> Vec<u8> {
        // Create a bit or byte sequence of a given length
        // Count that size may be not alligned with encoding. EG: not beeing fully divided by 8
        let mut sequence = vec![];
        let mut i = 0;
        let mut rng = Rng::create();
        let size = self.get_factored_size();
        while i <= size {
            sequence.push(rng.choose_random_binary_number());
            dbg!(&i, &size);
            i += 1;
        }
        sequence
    }

    fn get_factored_size(&self) -> u32 {
        let factor = match self.memory_unit {
            MemoryUnit::B => 1,
            MemoryUnit::K => 1 << 10,
            MemoryUnit::M => 1 << 20,
            MemoryUnit::G => 1 << 30,
        };

        self.size * factor
    }
}

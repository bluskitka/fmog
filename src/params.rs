use std::path::PathBuf;
use std::str::FromStr;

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
#[derive(Debug)]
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
    Size(f32),
    MemoryUnit(MemoryUnit),
    Path(PathBuf),
    Extensions(FileExtensions),
}

#[derive(Debug)]
pub struct FileConfig {
    size: f32,
    memory_unit: MemoryUnit,
    pub path: PathBuf,
    extension: FileExtensions,
}

impl FileConfig {
    pub fn create_default(
        size: f32,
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

    fn set_size(&mut self, size: f32) {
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
}

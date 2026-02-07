use crate::params::{MaxFileSizeType, MemoryUnit};

pub const PARSE_ERROR_MESSAGE: &str = "Error during param parsing";
pub const SIZE_PARAM_NAME: &str = "size";
pub const MEM_UNIT_PARAM_NAME: &str = "unit";
pub const PATH_PARAM_NAME: &str = "path";
pub const DEFAULT_FILE_SIZE: MaxFileSizeType = 1;
pub const DEFAULT_MEMORY_UNIT: MemoryUnit = MemoryUnit::M;
pub const NO_FILE_PROVIDED: &str = "No file name provided";
pub const NO_FILE_EXTENSION_PROVIDED: &str = "No file extension provided";

pub const UNSUPPORTED_FILE_EXTENSION: &str = "This file extension is not supported";

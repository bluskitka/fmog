use crate::params::{MaxFileSizeType, MemoryUnit};
use std::collections::HashMap;

pub const PARSE_ERROR_MESSAGE: &str = "Error during param parsing";
pub const SIZE_PARAM_NAME: &str = "size";
pub const MEM_UNIT_PARAM_NAME: &str = "unit";
pub const PATH_PARAM_NAME: &str = "path";
pub const DEFAULT_FILE_SIZE: MaxFileSizeType = 1;
pub const DEFAULT_MEMORY_UNIT: MemoryUnit = MemoryUnit::M;
pub const NO_FILE_PROVIDED: &str = "No file name provided";
pub const NO_FILE_EXTENSION_PROVIDED: &str = "No file extension provided";

pub const UNSUPPORTED_FILE_EXTENSION: &str = "This file extension is not supported";

pub const fn size_factor(unit: MemoryUnit) -> u32 {
    match unit {
        MemoryUnit::B => 1,
        MemoryUnit::K => 1 << 10,
        MemoryUnit::M => 1 << 20,
        MemoryUnit::G => 1 << 30,
    }
}

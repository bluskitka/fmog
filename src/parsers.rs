use crate::constants::{
    MEM_UNIT_PARAM_NAME, PARSE_ERROR_MESSAGE, SIZE_PARAM_NAME, UNSUPPORTED_FILE_EXTENSION,
};
use crate::params::{AllowedParams, FileExtensions, MaxFileSizeType, MemoryUnit};

use std::collections::VecDeque;

use std::ffi::OsStr;
use std::path::PathBuf;

pub fn parse_memory_unit(string: &str) -> MemoryUnit {
    if let Ok(memory_unit) = string.parse() {
        memory_unit
    } else {
        panic!("{PARSE_ERROR_MESSAGE}")
    }
}

pub fn parse_size(string: &str) -> MaxFileSizeType {
    dbg!(string);
    let size = match string.parse::<f32>() {
        Ok(size) => size,
        _ => panic!("{PARSE_ERROR_MESSAGE}"),
    };

    if 0.0 >= size {
        panic!("{PARSE_ERROR_MESSAGE}")
    };
    size as MaxFileSizeType
}

pub fn is_valid_file_dir_path(path: &PathBuf) -> bool {
    match path.parent() {
        Some(parent) => parent.exists() && parent.is_dir(),
        None => false,
    }
}

pub fn parse_file_path(string: &str) -> PathBuf {
    let path = PathBuf::from(string);
    if !is_valid_file_dir_path(&path) {
        panic!("Given file path contains invalid directory")
    }

    path
}

pub fn parse_file_extension(path: &PathBuf) -> FileExtensions {
    if let Ok(extension) = path
        .extension()
        .and_then(OsStr::to_str)
        .expect("{NO_FILE_EXTENSION_PROVIDED}")
        .parse()
    {
        extension
    } else {
        panic!("{UNSUPPORTED_FILE_EXTENSION}")
    }
}

fn serialise_instruction(instruction: &str, instruction_value: &str) -> AllowedParams {
    match instruction {
        SIZE_PARAM_NAME => AllowedParams::Size(parse_size(instruction_value)),
        MEM_UNIT_PARAM_NAME => AllowedParams::MemoryUnit(parse_memory_unit(instruction_value)),
        _ => panic!("{PARSE_ERROR_MESSAGE}"),
    }
}

pub fn parse_params(mut params_queue: VecDeque<String>) -> Vec<AllowedParams> {
    let mut config_instuctions: Vec<AllowedParams> = vec![];
    let mut params_length: usize = params_queue.len();

    while params_length > 0 {
        let instruction_key: Option<String> = params_queue.pop_front();
        let instruction_value: Option<String> = params_queue.pop_front();
        let serialised_instruction = serialise_instruction(
            instruction_key.expect(PARSE_ERROR_MESSAGE).as_str(),
            instruction_value.expect(PARSE_ERROR_MESSAGE).as_str(),
        );
        config_instuctions.push(serialised_instruction);

        params_length -= 2;
    }
    config_instuctions
}

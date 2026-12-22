use std::{
    fs,
    path::{PathBuf, absolute},
};

pub fn get_may_exist_abs_path(file_path: &str) -> Option<PathBuf> {
    match absolute(file_path) {
        Ok(abs_file_path) => Some(abs_file_path),
        Err(_) => None,
    }
}

pub fn get_existing_abs_path(file_path: &str) -> Option<PathBuf> {
    match fs::canonicalize(file_path) {
        Ok(abs_file_path) => Some(abs_file_path),
        Err(_) => None,
    }
}

pub fn get_abs_path(file_path: &str) -> Option<PathBuf> {
    if file_path.ends_with(".img") {
        return get_existing_abs_path(file_path);
    }
    get_may_exist_abs_path(file_path)
}

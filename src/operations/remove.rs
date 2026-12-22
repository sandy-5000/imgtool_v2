use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::PathBuf,
};

use crate::{operations::list::list_img, types::img_entry::ImgEntry};

fn is_pattern_matched(
    entry: &ImgEntry,
    patterns: &Vec<String>,
    exact_match: bool,
    matched_names: &mut Vec<String>,
) -> bool {
    let name = &entry.name;

    let flag = patterns.iter().any(|pattern| {
        if exact_match {
            name == pattern
        } else {
            name.contains(pattern)
        }
    });

    if flag {
        matched_names.push(name.to_string());
    }

    flag
}

pub fn remove_from_img(
    patterns: Vec<String>,
    img_path: PathBuf,
    file: Option<&mut File>,
    path_in_args: &str,
    exact_match: bool,
    log: bool,
) -> std::io::Result<()> {
    let mut owned_file;
    let file = match file {
        Some(file) => file,
        None => {
            owned_file = match OpenOptions::new().read(true).write(true).open(&img_path) {
                Ok(file) => file,
                Err(err) => {
                    println!("Error opening file {}: {}", path_in_args, err);
                    return Ok(());
                }
            };
            &mut owned_file
        }
    };

    let mut header = [0u8; 4];
    file.read_exact(&mut header)?;

    if &header != b"VER2" {
        println!("File version not supported {}", path_in_args);
        return Ok(());
    }

    let mut count_bytes = [0u8; 4];
    file.read_exact(&mut count_bytes)?;

    let mut entry_names: Vec<String> = vec![];

    file.seek(SeekFrom::Start(0))?;
    let entries = list_img(img_path, Some(&file), path_in_args, false, false)?;
    let filtered_entries: Vec<ImgEntry> = entries
        .into_iter()
        .filter(|x| !is_pattern_matched(x, &patterns, exact_match, &mut entry_names))
        .collect();

    let mut buffer = Vec::with_capacity(filtered_entries.len() * 32);
    for entry in &filtered_entries {
        buffer.extend_from_slice(&entry.to_bytes());
    }

    file.seek(SeekFrom::Start(8))?;
    file.write_all(&buffer)?;

    file.seek(SeekFrom::Start(4))?;
    file.write_all(&(filtered_entries.len() as u32).to_le_bytes())?;

    if log {
        let remove_count = entry_names.len();
        println!("");
        for name in entry_names {
            println!("  {:<24} Removed", name);
        }
        println!("\nTotal entries removed: {}\n", remove_count);
    }

    Ok(())
}

use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::PathBuf,
};

use crate::{
    helpers::path::get_existing_abs_path, operations::list::list_img, types::img_entry::ImgEntry,
};

fn append_file_to_img(
    file_name: &str,
    file: &mut File,
    dir_entry_offset: &mut u64,
    end_offset: &mut u64,
    log: bool,
) -> std::io::Result<()> {
    let file_path = get_existing_abs_path(file_name);

    if file_path.is_none() {
        println!("File: {} doesn't exists", file_name);
        return Ok(());
    }

    let file_path = file_path.unwrap();
    let entry_name = file_path.file_name().unwrap().to_string_lossy();

    let mut entry_file = File::open(&file_path)?;
    let file_size = entry_file.metadata()?.len();

    let new_img_entry = ImgEntry {
        offset: (*end_offset / 2048) as u32,
        size: file_size.div_ceil(2048) as u32,
        name: entry_name.to_string(),
    };

    file.seek(SeekFrom::Start(*dir_entry_offset))?;
    file.write_all(&new_img_entry.to_bytes())?;

    file.seek(SeekFrom::Start(*end_offset))?;
    std::io::copy(&mut entry_file, file)?;

    if log {
        println!("Added Entry: {}", entry_name);
    }

    *dir_entry_offset += 32;
    *end_offset += file_size.div_ceil(2048) * 2048;

    Ok(())
}

pub fn add_to_img(
    files: Vec<String>,
    img_path: PathBuf,
    file: Option<&mut File>,
    path_in_args: &str,
    log: bool,
) -> std::io::Result<()> {
    let mut owned_file;
    let mut file = match file {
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

    let entry_count = u32::from_le_bytes(count_bytes);

    file.seek(SeekFrom::Start(0))?;
    let mut entries = list_img(img_path, Some(&file), path_in_args, false, false)?;

    let mut sorted_indexes: Vec<(u64, usize)> = entries
        .iter()
        .enumerate()
        .map(|(index, x)| ((x.offset * 2048) as u64, index))
        .collect();
    sorted_indexes.sort();

    let new_entries = files.len();
    let mut dir_offset_occupied = 8 + entry_count as u64 * 32;
    let dir_offset_needed = dir_offset_occupied + new_entries as u64 * 32;

    let end_offset = file.seek(SeekFrom::End(0))?;
    let mut end_offset = end_offset.div_ceil(2048) * 2048;

    for i in 0..entry_count as usize {
        if sorted_indexes[i].0 > dir_offset_needed {
            break;
        }

        let index = sorted_indexes[i].1;
        let bytes_to_move = entries[index].size as u64 * 2048;
        file.seek(SeekFrom::Start((entries[index].offset * 2048) as u64))?;

        let mut data = vec![0u8; bytes_to_move as usize];
        file.read_exact(&mut data)?;

        file.seek(SeekFrom::Start(end_offset))?;
        file.write_all(&data)?;

        let dir_offset = 8 + index as u64 * 32;
        file.seek(SeekFrom::Start(dir_offset))?;
        let new_offset = end_offset.div_ceil(2048) as u32;
        entries[index].offset = new_offset;
        file.write_all(&new_offset.to_le_bytes())?;

        end_offset += bytes_to_move.div_ceil(2048) * 2048;
    }

    let mut status_success = 0u32;
    let mut status_failed = 0u32;

    println!();

    for file_name in files.into_iter() {
        match append_file_to_img(
            &file_name,
            &mut file,
            &mut dir_offset_occupied,
            &mut end_offset,
            log,
        ) {
            Ok(()) => {
                status_success += 1;
            }
            Err(_) => {
                status_failed += 1;
                println!("Failed to Add: {}", file_name);
            }
        };
    }

    file.seek(SeekFrom::Start(4))?;
    file.write_all(&(entry_count + status_success).to_le_bytes())?;

    println!(
        "\nAdded\n  Success: {}\n  Failed : {}",
        status_success, status_failed
    );

    Ok(())
}

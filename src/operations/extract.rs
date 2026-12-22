use std::{
    fs::{File, create_dir_all},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

use crate::helpers::utils::format_size;

fn extract_file(
    img: &mut File,
    name: &str,
    folder_path: &Path,
    size: u32,
    offset: u32,
) -> std::io::Result<()> {
    let current_pos = img.stream_position()?;

    let byte_offset = offset as u64 * 2048;
    let byte_size = size as u64 * 2048;

    img.seek(SeekFrom::Start(byte_offset))?;
    create_dir_all(folder_path)?;

    let output_path = folder_path.join(name);
    let mut output = File::create(output_path)?;

    let mut limited = img.take(byte_size);
    std::io::copy(&mut limited, &mut output)?;

    img.seek(SeekFrom::Start(current_pos))?;

    Ok(())
}

pub fn extract_from_img(
    pattern: &str,
    img_path: PathBuf,
    file: Option<&mut File>,
    path_in_args: &str,
    log: bool,
) -> std::io::Result<()> {
    let mut owned_file;
    let mut file = match file {
        Some(file) => file,
        None => {
            owned_file = match File::open(&img_path) {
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

    let mut entry = [0u8; 32];

    println!("\n");
    let mut match_entries = 0u32;
    let mut success_entries = 0u32;

    let folder_path = Path::new("extracted");

    println!("+----------------------------+----------------+----------------+-----------+");
    println!(
        "|{:^28}|{:^16}|{:^16}|{:^11}|",
        "Name", "Offset", "Size", "Status"
    );
    println!("+----------------------------+----------------+----------------+-----------+");

    for _ in 0..entry_count as usize {
        file.read_exact(&mut entry)?;

        let offset = u32::from_le_bytes(entry[0..4].try_into().unwrap());
        let size = u32::from_le_bytes(entry[4..8].try_into().unwrap());

        let name_bytes = &entry[8..32];
        let name_end = name_bytes.iter().position(|&b| b == 0).unwrap_or(24);

        let name = String::from_utf8_lossy(&name_bytes[..name_end]).into_owned();

        if !name.to_lowercase().contains(&pattern.to_lowercase()) {
            continue;
        }

        match_entries += 1;

        let status = match extract_file(&mut file, &name, folder_path, size, offset) {
            Ok(()) => {
                success_entries += 1;
                "success"
            }
            Err(_) => "failed",
        };

        if log {
            let size_kb = size * 2;
            println!(
                "|  {:<26}|  {:<14}|  {:<14}|  {:<9}|",
                name,
                offset,
                format_size(size_kb),
                status
            );
        }
    }

    if log && entry_count > 0 {
        println!("+----------------------------+----------------+----------------+-----------+");
    }

    println!("\nMatched Entries: {}/{}\n", match_entries, entry_count);
    println!(
        "Extracted\n  Success: {}\n  Failed : {}\n",
        success_entries,
        match_entries - success_entries,
    );

    Ok(())
}

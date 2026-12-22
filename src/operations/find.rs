use std::{fs::File, io::Read, path::PathBuf};

use crate::helpers::utils::format_size;

pub fn find_in_img(
    pattern: &str,
    img_path: PathBuf,
    file: Option<&File>,
    path_in_args: &str,
    log_all: bool,
) -> std::io::Result<()> {
    let owned_file;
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
            &owned_file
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

    println!("+----------------------------+----------------+----------------+");
    println!("|{:^28}|{:^16}|{:^16}|", "Name", "Offset", "Size");
    println!("+----------------------------+----------------+----------------+");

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
        let size_kb = size * 2;
        println!(
            "|  {:<26}|  {:<14}|  {:<14}|",
            name,
            offset,
            format_size(size_kb)
        );

        if !log_all {
            let mut input = String::new();
            std::io::stdin().read_line(&mut input)?;

            print!("\x1B[1A\x1B[2K");
            if !input.trim().is_empty() {
                break;
            }
        }
    }

    if entry_count > 0 {
        println!("+----------------------------+----------------+----------------+");
    }

    println!("\nMatch Entries: {}/{}\n", match_entries, entry_count);

    Ok(())
}

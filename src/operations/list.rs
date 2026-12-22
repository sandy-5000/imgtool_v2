use std::{fs::File, io::Read, path::PathBuf};

use crate::{helpers::utils::format_size, types::img_entry::ImgEntry};

pub fn list_img(
    img_path: PathBuf,
    file: Option<&File>,
    path_in_args: &str,
    log: bool,
    chunks: bool,
) -> std::io::Result<Vec<ImgEntry>> {
    let owned_file;
    let mut file = match file {
        Some(file) => file,
        None => {
            owned_file = match File::open(&img_path) {
                Ok(file) => file,
                Err(err) => {
                    println!("Error opening file {}: {}", path_in_args, err);
                    return Ok(vec![]);
                }
            };
            &owned_file
        }
    };

    let mut header = [0u8; 4];
    file.read_exact(&mut header)?;

    if &header != b"VER2" {
        println!("{:#?}", header);
        println!("File version not supported {}", path_in_args);
        return Ok(vec![]);
    }

    let mut count_bytes = [0u8; 4];
    file.read_exact(&mut count_bytes)?;

    let entry_count = u32::from_le_bytes(count_bytes);

    let mut entry = [0u8; 32];

    let mut entries: Vec<ImgEntry> = if log {
        vec![]
    } else {
        vec![ImgEntry::default(); entry_count as usize]
    };

    if log {
        println!("\nTotal Entries: {}\n", entry_count);

        println!("+----------------------------+----------------+----------------+");
        println!("|{:^28}|{:^16}|{:^16}|", "Name", "Offset", "Size");
        println!("+----------------------------+----------------+----------------+");
    }

    for i in 0..entry_count as usize {
        file.read_exact(&mut entry)?;

        let offset = u32::from_le_bytes(entry[0..4].try_into().unwrap());
        let size = u32::from_le_bytes(entry[4..8].try_into().unwrap());

        let name_bytes = &entry[8..32];
        let name_end = name_bytes.iter().position(|&b| b == 0).unwrap_or(24);

        let name = String::from_utf8_lossy(&name_bytes[..name_end]).into_owned();

        if log {
            if chunks && i != 0 && i % 100 == 0 {
                let mut input = String::new();
                std::io::stdin().read_line(&mut input)?;

                print!("\x1B[1A\x1B[2K");
                if !input.trim().is_empty() {
                    break;
                }
            }

            let size_kb = size * 2;
            println!(
                "|  {:<26}|  {:<14}|  {:<14}|",
                name,
                offset,
                format_size(size_kb)
            );
        } else {
            entries[i].offset = offset;
            entries[i].size = size;
            entries[i].name = name;
        }
    }

    if log && entry_count > 0 {
        println!("+----------------------------+----------------+----------------+");
    }

    Ok(entries)
}

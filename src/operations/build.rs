use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::PathBuf,
    time::Instant,
};

use crate::operations::list::list_img;

pub fn rebuild_img(
    img_path: PathBuf,
    file: Option<&mut File>,
    path_in_args: &str,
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

    let entry_count = u32::from_le_bytes(count_bytes);

    file.seek(SeekFrom::Start(0))?;
    let mut entries = list_img(img_path, Some(&file), path_in_args, false, false)?;

    let mut sorted_indexes: Vec<(u64, usize)> = entries
        .iter()
        .enumerate()
        .map(|(index, x)| ((x.offset * 2048) as u64, index))
        .collect();
    sorted_indexes.sort();

    let mut data_offset = ((8 + entry_count * 32) as u64).div_ceil(2048) * 2048;

    const CHUNK_SIZE: usize = 1024 * 1024;
    let mut buffer = [0u8; CHUNK_SIZE];

    println!();

    let start_time = Instant::now();
    file.seek(SeekFrom::Start(0))?;

    for (i, (old_offset, index)) in sorted_indexes.into_iter().enumerate() {
        let old_offset = old_offset as u64;
        let size = entries[index].size as u64 * 2048;

        if old_offset == data_offset {
            data_offset += size;
            print!("\rProcessed {}/{}", i + 1, entry_count);
            continue;
        }

        let mut remaining = size;
        let mut src = old_offset;
        let mut dst = data_offset;

        while remaining > 0 {
            let chunk_size = remaining.min(CHUNK_SIZE as u64) as usize;

            file.seek(SeekFrom::Start(src))?;
            file.read_exact(&mut buffer[..chunk_size])?;

            file.seek(SeekFrom::Start(dst))?;
            file.write_all(&buffer[..chunk_size])?;

            src += chunk_size as u64;
            dst += chunk_size as u64;
            remaining -= chunk_size as u64;
        }

        let new_offset = (data_offset / 2048) as u32;
        entries[index].offset = new_offset;
        data_offset += size;

        print!("\rProcessed {}/{}", i + 1, entry_count);
        io::stdout().flush()?;
    }

    let mut buffer = Vec::with_capacity(entries.len() * 32);
    for entry in &entries {
        buffer.extend_from_slice(&entry.to_bytes());
    }

    file.seek(SeekFrom::Start(8))?;
    file.write_all(&buffer)?;

    file.set_len(data_offset)?;

    println!("\n\nFile: {}", path_in_args);
    println!("Completed in {:.2?}\n", start_time.elapsed());

    Ok(())
}

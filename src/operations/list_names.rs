use std::{fs::File, io::Read, path::PathBuf};

pub fn list_names_img(
    img_path: PathBuf,
    file: Option<&File>,
    path_in_args: &str,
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

    println!("\nTotal Entries: {}\n", entry_count);

    for _ in 0..entry_count as usize {
        file.read_exact(&mut entry)?;

        let name_bytes = &entry[8..32];
        let name_end = name_bytes.iter().position(|&b| b == 0).unwrap_or(24);

        let name = String::from_utf8_lossy(&name_bytes[..name_end]).into_owned();

        println!("{}", name);
    }

    Ok(())
}

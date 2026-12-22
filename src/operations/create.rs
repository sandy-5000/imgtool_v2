use std::{
    fs::File,
    io::Write,
    path::{Path, PathBuf},
};

pub fn create_empty_img(img_path: PathBuf, path_in_args: &str) -> std::io::Result<()> {
    if !img_path.extension().is_some_and(|ext| ext == "img") {
        println!("File name must ends with .img: {}", path_in_args);
        return Ok(());
    }

    if img_path.exists() {
        println!("File already exists: {}", path_in_args);
        return Ok(());
    }

    if !img_path.parent().is_some_and(|parent| parent.is_dir()) {
        println!(
            "Parent Folder doesn't exists: {}",
            img_path
                .parent()
                .unwrap_or(Path::new("."))
                .to_string_lossy()
        );
        return Ok(());
    }

    let header: [u8; 8] = [b'V', b'E', b'R', b'2', 0, 0, 0, 0];

    let mut file = File::create(&img_path)?;
    file.write_all(&header)?;

    println!("Created: {}", path_in_args);

    Ok(())
}

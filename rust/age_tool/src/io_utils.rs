use std::env;
use std::fs;
use std::io;
use chrono::Local;

pub async fn read_file(path: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let bytes: Vec<u8> = fs::read(path)?;
    println!("Read {} bytes from file: {}", bytes.len(), path);
    Ok(bytes)
}

pub async fn write_file(path: &str, data: &[u8]) -> io::Result<()> {
    fs::write(path, data)?;
    println!("Wrote {} bytes to file: {}", data.len(), path);
    Ok(())
}

pub fn get_encrypted_file_name(file: &str) -> String {
    let full_name= file.replace(".unsafe", "");
    let (suffix, name_without_idx) = get_names(full_name.as_str());
    format!("{}.{}.{}.age", name_without_idx, get_timestamp(), suffix)
}

pub fn get_decrypted_file_name(file: &str) -> String {
    let full_name= file.strip_suffix(".age").unwrap();
    let (suffix, name_without_idx) = get_names(full_name);
    format!(
        "{}",
        format!("{}.unsafe.{}.{}", name_without_idx,  get_timestamp(), suffix)
    )
}

pub fn get_names(full_name: &str) -> (&str, &str) {
    let idx = full_name.rfind(".").ok_or(full_name.len()).unwrap();
    let suffix = &full_name[idx+1..];
    let name_without_idx = &full_name[0..idx];
    (suffix, name_without_idx)
}

pub fn get_files(folder: &str, action: &str) -> io::Result<Vec<String>> {
    let mut files: Vec<String> = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();

        // Skip subdirectories and check extension (e.g., ".txt" or ".age")
        if path.is_file()
            && (path.to_string_lossy().contains(".unsafe") && action == "e"
                || path.to_string_lossy().ends_with(".age") && action == "d")
        {
            println!("Found file: {}", path.display());
            files.push(path.to_string_lossy().to_string());
        }
    }
    Ok(files)
}

pub fn get_args() -> (String, String, String) {
    let args: Vec<String> = env::args().collect();

    if args.len() < 4 {
        eprintln!("Usage: {} <e|d> <key_path> <file_path>", args[0]);
        std::process::exit(1);
    }

    let action = &args[1];
    let key_path = &args[2];
    let file_path = &args[3];

    println!("Running '{action} with key in '{key_path} ' on ' {file_path}'");
    (action.to_string(), key_path.to_string(), file_path.to_string())
}

pub fn get_timestamp() -> String {
    Local::now().format("%Y%m%d%H%M%S").to_string()
}
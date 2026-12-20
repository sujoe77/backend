use std::env;
use std::fs;
use std::fs::File;
use std::io::{self};
use std::iter;
use std::str::FromStr;

pub fn encrypt_file(
    input_path: &str,
    output_path: &str,
    recipient: &age::pq::Recipient,
) -> Result<(), Box<dyn std::error::Error>> {
    print!(
        "Encrypting {} to {} using recipient: {}\n",
        input_path, output_path, "*"
    );

    let mut input = File::open(input_path)?;
    let output = File::create(output_path)?;

    let encryptor = age::Encryptor::with_recipients(iter::once(recipient as &dyn age::Recipient))
        .expect("at least one recipient provided");

    let mut writer = encryptor.wrap_output(output)?;
    io::copy(&mut input, &mut writer)?;
    writer.finish()?;

    Ok(())
}

pub fn decrypt_file(
    encrypted_path: &str,
    decrypted_path: &str,
    identity: &age::pq::Identity,
) -> Result<(), Box<dyn std::error::Error>> {
    print!(
        "Decrypting {} to {} using identity: {}\n",
        encrypted_path, decrypted_path, "*"
    );

    let input = File::open(encrypted_path)?;
    let mut output = File::create(decrypted_path)?;

    let decryptor = age::Decryptor::new(input)?;
    let mut reader = decryptor.decrypt(iter::once(identity as &dyn age::Identity))?;

    io::copy(&mut reader, &mut output)?;
    Ok(())
}

pub fn load_recipient(path: &str) -> Result<age::pq::Recipient, Box<dyn std::error::Error>> {
    let key_str = fs::read_to_string(path)?;
    // Parse "age1..." into a Recipient
    let recipient = age::pq::Recipient::from_str(key_str.trim())
        .map_err(|e| format!("Invalid recipient key: {e}"))?;
    Ok(recipient)
}

pub fn load_identity(path: &str) -> Result<age::pq::Identity, Box<dyn std::error::Error>> {
    let key_str = fs::read_to_string(path)?;
    // Parse "AGE-SECRET-KEY-1..." into an Identity
    let identity = age::pq::Identity::from_str(key_str.trim())
        .map_err(|e| format!("Invalid identity key: {e}"))?;
    Ok(identity)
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
    (action.clone(), key_path.clone(), file_path.clone())
}

pub fn get_files(folder: &str, action: &str) -> io::Result<Vec<String>> {
    let mut files: Vec<String> = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();

        // Skip subdirectories and check extension (e.g., ".txt" or ".age")
        if path.is_file()
            && (path.to_string_lossy().ends_with(".unsafe") && action == "e"
                || path.to_string_lossy().ends_with(".age") && action == "d")
        {
            println!("Found file: {}", path.display());
            files.push(path.to_string_lossy().to_string());
        }
    }

    Ok(files)
}

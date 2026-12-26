pub mod entity;
pub mod io_utils;

use crate::entity::Keys;
use crate::io_utils::{get_decrypted_file_name, get_encrypted_file_name};
use age::{Decryptor, Encryptor};
use std::error::Error;
use std::fs;
use std::fs::File;
use std::io::Read;
use std::io::Write;
use std::io::{self};
use std::iter;
use std::str::FromStr;
use std::sync::Arc;
use std::thread;
use std::time::Instant;

pub fn encrypt_file(input_path: &str, keys: &Keys) -> Result<(), Box<dyn std::error::Error>> {
    let output_path = get_encrypted_file_name(input_path);
    print!(
        "Encrypting {} to {} using recipient: {}\n",
        input_path, output_path, "*"
    );

    let mut input = File::open(input_path)?;
    let output = File::create(output_path.as_str())?;
    let recipient = keys.recipient.as_ref().ok_or("Recipient key not found")?;

    let encryptor = Encryptor::with_recipients(iter::once(recipient as &dyn age::Recipient))
        .expect("at least one recipient provided");

    let mut writer = encryptor.wrap_output(output)?;
    io::copy(&mut input, &mut writer)?;
    writer.finish()?;

    Ok(())
}

pub fn decrypt_file(encrypted_path: &str, keys: &Keys) -> Result<(), Box<dyn std::error::Error>> {
    let decrypted_path = get_decrypted_file_name(encrypted_path);
    print!(
        "Decrypting {} to {} using identity: {}\n",
        encrypted_path, decrypted_path, "*"
    );

    let input = File::open(encrypted_path)?;
    let mut output = File::create(decrypted_path)?;
    let identity = keys.identity.as_ref().ok_or("Identity key not found")?;

    let decryptor = Decryptor::new(input)?;
    let mut reader = decryptor.decrypt(iter::once(identity as &dyn age::Identity))?;

    io::copy(&mut reader, &mut output)?;
    Ok(())
}

pub fn encrypt_bytes(plaintext: &[u8], keys: &Keys) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let recipient = keys.recipient.as_ref().ok_or("Recipient key not found")?;
    let encryptor = Encryptor::with_recipients(iter::once(recipient as &dyn age::Recipient))?;

    let mut encrypted = vec![];
    let mut writer = encryptor.wrap_output(&mut encrypted)?;
    writer.write_all(plaintext)?;
    writer.finish()?; // Required: flushes and authenticates the final chunk

    Ok(encrypted)
}

pub fn decrypt_bytes(
    ciphertext: &[u8],
    keys: &Keys,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let identity = keys.identity.as_ref().ok_or("Identity key not found")?;
    let decryptor = Decryptor::new(ciphertext)?;

    let mut decrypted = vec![];
    let mut reader = decryptor.decrypt(iter::once(identity as &dyn age::Identity))?;
    reader.read_to_end(&mut decrypted)?;

    Ok(decrypted)
}

pub async fn load_recipient(path: &str) -> Result<age::pq::Recipient, Box<dyn std::error::Error>> {
    let key_str = fs::read_to_string(path)?;
    // Parse "age1..." into a Recipient
    let recipient = age::pq::Recipient::from_str(key_str.trim())
        .map_err(|e| format!("Invalid recipient key: {e}"))?;
    Ok(recipient)
}

pub async fn load_identity(path: &str) -> Result<age::pq::Identity, Box<dyn std::error::Error>> {
    let key_str = fs::read_to_string(path)?;
    // Parse "AGE-SECRET-KEY-1..." into an Identity
    let identity = age::pq::Identity::from_str(key_str.trim())
        .map_err(|e| format!("Invalid identity key: {e}"))?;
    Ok(identity)
}

pub fn process_files<F>(
    files: Vec<String>,
    keys: Keys,
    f: F,
) -> Result<(), Box<dyn std::error::Error>>
where
    F: Fn(&str, &Keys) -> Result<(), Box<dyn std::error::Error>> + Send + Sync + 'static,
{
    let mut handles: Vec<std::thread::JoinHandle<()>> = Vec::new();
    let f = Arc::new(f);
    for file in files {
        let f = Arc::clone(&f);
        let ks = keys.clone();
        handles.push(thread::spawn(move || {
            let start = Instant::now();
            f(&file, &ks).unwrap();
            let elapsed_ns: u128 = start.elapsed().as_nanos();
            println!("Processing file: {file} took {elapsed_ns} ns");
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    Ok(())
}

pub async fn load_keys(path: &str) -> Result<Keys, Box<dyn std::error::Error>> {
    let recipient = load_recipient(format!("{}/{}", path, "recipient.key").as_str()).await;
    let identity = load_identity(format!("{}/{}", path, "identity.key").as_str()).await;

    /*println!("Public key (Recipient): {}", recipient);
    println!(
        "Private key (Identity): {}",
        identity.to_string().expose_secret()
    );*/
    Ok(Keys {
        identity: Some(identity?),
        recipient: Some(recipient?),
    })
}

pub fn get_func(
    action: &str,
) -> fn(&str, &crate::entity::Keys) -> Result<(), Box<dyn Error + 'static>> {
    match action {
        "e" => encrypt_file,
        "d" => decrypt_file,
        _ => {
            eprintln!(
                "Invalid action: {}. Use 'e' for encrypt or 'd' for decrypt.",
                action
            );
            std::process::exit(1);
        }
    }
}

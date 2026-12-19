use std::fs::File;
use std::io::{self};
use std::iter;

pub fn encrypt_file(
    input_path: &str,
    output_path: &str,
    recipient: &age::pq::Recipient,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut input = File::open(input_path)?;
    let output = File::create(output_path)?;

    // Create an encryptor targeting the recipient's X25519 public key
    let encryptor = age::Encryptor::with_recipients(iter::once(recipient as &dyn age::Recipient))
        .expect("at least one recipient provided");

    // Stream data through the encryptor (handles chunking & ChaCha20-Poly1305 automatically)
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
    let input = File::open(encrypted_path)?;
    let mut output = File::create(decrypted_path)?;

    let decryptor = age::Decryptor::new(input)?;
    let mut reader = decryptor.decrypt(iter::once(identity as &dyn age::Identity))?;

    io::copy(&mut reader, &mut output)?;
    Ok(())
}

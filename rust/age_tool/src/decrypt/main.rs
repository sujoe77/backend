use age::secrecy::ExposeSecret;
use age_tool::{encrypt_file, decrypt_file};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Generate a new X25519 keypair (save these strings securely to reuse later)
    let identity = age::pq::Identity::generate();
    let recipient = identity.to_public();

    println!("Public key (Recipient): {}", recipient);
    println!(
        "Private key (Identity): {}",
        identity.to_string().expose_secret()
    );

    // 2. Create a sample file
    std::fs::write("secret.txt", b"Hello from Rust without RSA!")?;

    // 3. Encrypt and decrypt
    encrypt_file("secret.txt", "secret.txt.age", &recipient)?;
    decrypt_file("secret.txt.age", "decrypted.txt", &identity)?;

    let restored = std::fs::read_to_string("decrypted.txt")?;
    println!("Decrypted content: {}", restored);

    Ok(())
}

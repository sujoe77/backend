use age::secrecy::ExposeSecret;


fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Generate a new X25519 keypair (save these strings securely to reuse later)
    let identity = age::pq::Identity::generate();
    let recipient = identity.to_public();

    println!("Public key (Recipient): [{}]", recipient);
    println!(
        "Private key (Identity): [{}]",
        identity.to_string().expose_secret()
    );

    Ok(())
}

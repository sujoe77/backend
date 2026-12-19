use age::secrecy::ExposeSecret;


fn main() -> Result<(), Box<dyn std::error::Error>> {
    let identity = age::pq::Identity::generate();
    let recipient = identity.to_public();

    println!("Public key (Recipient): [{}]", recipient);
    println!(
        "Private key (Identity): [{}]",
        identity.to_string().expose_secret()
    );

    std::fs::write("./keys/recipient.txt.tmp", recipient.to_string())?;
    std::fs::write("./keys/identity.txt.tmp", identity.to_string().expose_secret())?;

    Ok(())
}

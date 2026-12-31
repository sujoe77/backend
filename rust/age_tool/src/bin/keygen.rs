use age::secrecy::ExposeSecret;
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <output_folder>", args[0]);
        std::process::exit(1);
    }

    let output_folder = &args[1];
    let identity = age::pq::Identity::generate();
    let recipient = identity.to_public();

    println!("Public key (Recipient): [{}]", recipient);
    println!(
        "Private key (Identity): [{}]",
        identity.to_string().expose_secret()
    );

    std::fs::write(
        format!("{output_folder}/recipient.txt.tmp"),
        recipient.to_string(),
    )?;
    std::fs::write(
        format!("{output_folder}/identity.txt.tmp"),
        identity.to_string().expose_secret(),
    )?;
    println!("output to folder {output_folder}");
    Ok(())
}

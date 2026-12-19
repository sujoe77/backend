use age_tool::{decrypt_file, encrypt_file, load_identity, load_recipient, get_args, get_files};

pub const CURRENT_FOLDER: &str = "./age_tool";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (action, key_path, file_path) = get_args();

    let files = get_files(&file_path, &action)?;

    /*println!("Public key (Recipient): {}", recipient);
    println!(
        "Private key (Identity): {}",
        identity.to_string().expose_secret()
    );*/

    // 2. Create a sample file
    //std::fs::write("secret.txt", b"Hello from Rust without RSA!")?;
    let recipient = load_recipient(format!("{}/{}", key_path, "recipient.key").as_str())?;
    let identity = load_identity(format!("{}/{}", key_path, "identity.key").as_str())?;

    // 3. Encrypt and decrypt
    for file in files {
        println!("Processing file: {}", file);
        if action == "e" {
            encrypt_file(
                format!("{}",  file).as_str(),
                format!("{}", format!("{}.age.tmp", file.strip_suffix(".unsafe").unwrap())).as_str(),
                &recipient,
            )?;
        } else if action == "d" {
            decrypt_file(
                format!("{}", file).as_str(),
                format!("{}", format!("{}.unsafe.tmp", file.strip_suffix(".age").unwrap())).as_str(),
                &identity,
            )?;
        } else {
            eprintln!(
                "Invalid action: {}. Use 'e' for encrypt or 'd' for decrypt.",
                action
            );
            std::process::exit(1);
        }
    }
    Ok(())
}


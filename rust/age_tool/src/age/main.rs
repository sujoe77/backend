use age_tool::{load_keys, process_files};
use age_tool::io_utils::{get_files, get_args};
use futures::executor::block_on;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (action, key_path, file_path) = get_args();

    let keys = block_on(load_keys(key_path.as_str())).unwrap();

    let files = get_files(&file_path, &action)?;

    match action.as_str() {
        "e" => process_files(files, keys, age_tool::encrypt_file),
        "d" => process_files(files, keys, age_tool::decrypt_file),
        _ => {
            eprintln!(
                "Invalid action: {}. Use 'e' for encrypt or 'd' for decrypt.",
                action
            );
            std::process::exit(1);
        }
    }
}

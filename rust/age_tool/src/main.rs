use age_tool::io_utils::{get_args, get_files};
use age_tool::{get_func, load_keys, process_files};
use futures::executor::block_on;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let (action, key_path, file_path) = get_args();

    let func = get_func(&action);
    let files = get_files(&file_path, &action)?;
    let keys = block_on(load_keys(key_path.as_str()))?;

    process_files(files, keys, func)
}

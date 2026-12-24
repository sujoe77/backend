use futures::executor::block_on;

#[allow(dead_code)]

const FILE_NAME: &str = "./tests/text.txt";

#[test]
fn test_read_file() {
    use age_tool::io_utils;
    let bytes =  block_on(io_utils::read_file(&FILE_NAME)).unwrap();
    assert_eq!(bytes.len(), 11);
    assert_eq!("just a line".as_bytes(), &bytes);    
}

#[test]
fn test_write_file() {
    use age_tool::io_utils;
    let data = b"Hello, world!";
    let path = "./tests/output.txt";
    block_on(io_utils::write_file(path, data)).unwrap();

    // Read the file back to verify its contents
    let read_data = block_on(io_utils::read_file(path)).unwrap();
    assert_eq!(data, &read_data[..]);

    // Clean up the test file
    std::fs::remove_file(path).unwrap();
}
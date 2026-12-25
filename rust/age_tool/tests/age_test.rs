use futures::executor::block_on;
use age_tool::load_keys;
use std::fs;

#[allow(dead_code)]

const FILE_NAME: &str = "./tests/text.txt";

#[test]
fn test_encrypt_bytes() {
    let data = b"Hello, world!";
    let key_path = "./keys";
    let keys = block_on(load_keys(key_path)).unwrap();
    let encrypted_data = age_tool::encrypt_bytes(data, &keys).unwrap();
    assert_eq!(encrypted_data.len() > 0, true);
    assert_eq!(encrypted_data[0..21], b"age-encryption.org/v1".to_vec());
}

#[test]
fn test_decrypt_bytes() {
    let data = fs::read("./tests/text.txt").unwrap();
    let key_path = "./keys";
    let keys = block_on(load_keys(key_path)).unwrap();
    let bytes: Vec<u8> = fs::read("./tests/text.txt.age").unwrap();    
    let decrypted_data = age_tool::decrypt_bytes(&bytes, &keys).unwrap();
    assert_eq!(decrypted_data, data);
}
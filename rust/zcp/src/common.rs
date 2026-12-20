use std::env;
use std::io::{self, Read, Write};
use std::net::Shutdown;
use std::net::{Ipv4Addr, TcpStream};
use std::str::from_utf8;

pub const ADDR: Ipv4Addr = Ipv4Addr::new(192, 168, 50, 98);
pub const PORT: u16 = 8000;
pub const BUFFER_SIZE: usize = 1024;

pub fn to_number(input: &str) -> u16 {
    input.parse().unwrap()
}

pub fn to_u8(input: &str) -> u8 {
    input.parse().unwrap()
}

pub fn to_ip(input: &str) -> Ipv4Addr {
    let parts = input.split(".");
    let collection = parts.collect::<Vec<&str>>();
    Ipv4Addr::new(
        to_u8(collection[0]),
        to_u8(collection[1]),
        to_u8(collection[2]),
        to_u8(collection[3]),
    )
}

pub fn read_stream(
    mut stream: &TcpStream,
    ok_fn: fn(&TcpStream, [u8; BUFFER_SIZE], usize) -> bool,
    err_fn: fn(&TcpStream),
) {
    let mut data = [0 as u8; BUFFER_SIZE];
    while match stream.read(&mut data) {
        Ok(size) => ok_fn(stream, data, size),
        Err(_) => {
            err_fn(&stream);
            shutdown_stream(stream);
            false
        }
    } {}
}

fn shutdown_stream(stream: &TcpStream) {
    println!(
        "An error occurred, terminating connection with {}",
        stream.peer_addr().unwrap()
    );
    stream.shutdown(Shutdown::Both).unwrap();
}

pub fn read_stdin() -> String {
    let mut buffer = String::new();
    let _ = io::stdin().read_line(&mut buffer);
    buffer
}

pub fn print_bytes(_stream: &TcpStream, data: [u8; BUFFER_SIZE], size: usize) -> bool {
    println!(
        "got {:?} bytes from server: {:?}",
        size,
        from_utf8(&data[0..size]).unwrap()
    );
    size >= BUFFER_SIZE
}

pub fn get_ip_port() -> (Ipv4Addr, u16) {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        println!("Usage: server <ip> <port>");
        std::process::exit(1);
    }
    for arg in &args {
        println!("arg is {}", arg);
    }
    //println!("args is {}, {}, {}", args[0], args[1], args[2]);
    let ip: Ipv4Addr = to_ip(&args[1]);
    let port = to_number(&args[2]);
    println!("Hello from Server: {:?}:{:?}", ip, port);
    (ip, port)
}

pub fn write_stream(mut stream: &TcpStream, data: [u8; BUFFER_SIZE], size: usize) -> bool {
    stream.write(&data[0..size]).unwrap();
    true
}

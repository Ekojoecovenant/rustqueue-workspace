/* PART 1: The problem with basic errors

fn parse_port(s: &str) -> u16 {
    s.parse().unwrap()
}

fn main() {
    let port = parse_port("8080");
    println!("Port: {}", port);

    let bad = parse_port("notanumber");
    println!("Port: {}", bad);
}

*/

// ===============================================

/* PART 2: Result and the "?" operator

use std::num::ParseIntError;

fn parse_port(s: &str) -> Result<u16, ParseIntError> {
    let port = s.parse()?;
    Ok(port)
}

fn main() {
    match parse_port("8080") {
        Ok(port) => println!("Port: {}", port),
        Err(e) => println!("Failed to parse port: {}", e),
    }
    match parse_port("notanumber") {
        Ok(port) => println!("Port: {}", port),
        Err(e) => println!("Failed to parse port: {}", e),
    }
}

*/

// =====================================================

/* PART 3: The real problem: multiple error types
use anyhow::{Context, Result};
use std::fs;

fn read_port_from_file(path: &str) -> Result<u16> {
    let contents =
        fs::read_to_string(path).context(format!("failed to read file at path: {}", path))?;

    let port = contents
        .trim()
        .parse()
        .context(format!("expected a port number, got: {}", contents.trim()))?;

    Ok(port)
}

fn main() {
    match read_port_from_file("port.txt") {
        Ok(port) => println!("Port: {}", port),
        Err(e) => println!("Error: {}", e),
    }
}
*/

// ============================================================

/* Exercise

use anyhow::{Context, Result};
use std::env;

fn get_config_value(key: &str) -> Result<String> {
    let variable = env::var(key).context(format!(
        "failed to get the environment variable \"{}\"",
        key
    ))?;
    Ok(variable)
}

fn main() {
    match get_config_value("DATABASE_URL") {
        Ok(val) => println!("Got: {}", val),
        Err(e) => {
            println!("Error: {}", e);
            println!("Caused by: {:?}", e);
        }
    }
}
*/

// ===========================================

/* Consolidation exercise */

use std::env;

use anyhow::{Context, Result};

fn load_config() -> Result<(String, u16)> {
    let database_url = env::var("DATABASE_URL")
        .context(format!("failed to get the env variable \"DATABASE_URL\""))?;
    let port = env::var("PORT").context(format!("failed to get the env variable \"PORT\""))?;

    let port_parsed = port.parse::<u16>().context(format!(
        "failed to convert. \"{}\" is not a valid number",
        port
    ))?;

    Ok((database_url, port_parsed))
}

fn main() {
    match load_config() {
        Ok((database_url, port)) => println!("Database URL is {} on port {}", database_url, port),
        Err(e) => println!("Error: {}", e),
    }
}

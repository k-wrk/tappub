use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::io::Read;

pub fn calculate_url_sha256(url: &str) -> Result<String> {
    println!("Fetching tarball to compute sha256 checksum:\n  {}", url);
    let resp = ureq::get(url).call().with_context(|| format!("Failed to download archive from {}", url))?;
    
    let mut reader = resp.into_body().into_reader();
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 65536];

    loop {
        let bytes_read = reader.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    let hash_bytes = hasher.finalize();
    Ok(format!("{:x}", hash_bytes))
}

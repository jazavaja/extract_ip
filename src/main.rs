use std::fs;
use std::io;
use std::path::PathBuf;
use chrono::Local;
use rand::{rng, RngExt};


fn extract_ips(text: &str) -> Vec<&str> {
    let mut ips = Vec::new();

    for line in text.lines() {
        let line = line.trim();

        if let Some(pos) = line.find(':') {
            let maybe_ip = &line[..pos];

            if maybe_ip.chars().filter(|c| c.is_ascii_digit()).count() >= 3 {
                ips.push(maybe_ip);
            }
        }
    }

    ips
}

fn main() {
    println!("File path? (Enter = ip.txt)");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let input = input.trim();

    let path: PathBuf = if input.is_empty() {
        std::env::current_dir().unwrap().join("ip.txt")
    } else {
        PathBuf::from(input)
    };

    println!("Reading: {}", path.display());

    let content = fs::read_to_string(&path)
        .expect("Failed to read file");

    let ips = extract_ips(&content);


    let now = Local::now().format("%Y%m%d_%H%M%S");
    let mut rng = rng();
    let rand_num = rng.random_range(1000..9999);

    let filename = format!("output_ips_{}_{}.txt", now, rand_num);

    let output_path = std::env::current_dir()
        .unwrap()
        .join(filename);

    let result = ips.join("\n");

    fs::write(&output_path, &result)
        .expect("Failed to write output file");

    println!("\nSaved to: {}", output_path.display());
    println!("Total IPs: {}", ips.len());

    println!("\nDone. Press Enter to exit...");

    let mut exit = String::new();
    io::stdin().read_line(&mut exit).unwrap();
}
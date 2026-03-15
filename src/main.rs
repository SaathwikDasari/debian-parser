use std::fs::File;
use std::io::{ self, BufRead };
use std::path::Path;

fn main() {

    let file_path = "sample_control.txt";

    if let Ok(lines) = read_lines(file_path) {
        println!("Found the following binary packages:");

        for line in lines.flatten() {

            if line.starts_with("Package: ") {
                let package_name = line.trim_start_matches("Package: ").trim();
                println!("-{}", package_name);
            }
        }
    } else {
        eprintln!("Could not read teh file at: {}", file_path);
    }
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where 
    P: AsRef<Path>,
{
    let file = File::open(filename)?;

    Ok(io::BufReader::new(file).lines())
}
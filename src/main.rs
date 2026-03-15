use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

#[derive(Debug, Default)]
struct Paragraph {
    fields: HashMap<String, String>,
}

fn parse_control_file<P: AsRef<Path>>(filename: P) -> io::Result<Vec<Paragraph>> {
    let file = File::open(filename)?;
    let reader = io::BufReader::new(file);

    let mut paragraphs = Vec::new();
    let mut current_paragraph = Paragraph::default();
    let mut current_key: Option<String> = None;

    for line_result in reader.lines() {
        let line = line_result?;
        
        if line.trim().is_empty() {
            if !current_paragraph.fields.is_empty() {
                paragraphs.push(current_paragraph);
                current_paragraph = Paragraph::default();
                current_key = None;
            }
            continue;
        }

        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some(key) = &current_key {
                if let Some(val) = current_paragraph.fields.get_mut(key) {
                    val.push('\n');
                    val.push_str(&line);
                }
            }
        } 
        else if let Some(colon_idx) = line.find(':') {
            let key = line[..colon_idx].trim().to_string();
            let value = line[colon_idx + 1..].trim().to_string();
            current_paragraph.fields.insert(key.clone(), value);
            current_key = Some(key);
        }
    }

    if !current_paragraph.fields.is_empty() {
        paragraphs.push(current_paragraph);
    }

    Ok(paragraphs)
}

fn main() -> io::Result<()> {
    let file_path = "sample_control.txt";
    
    println!("Parsing {}...\n", file_path);
    let paragraphs = parse_control_file(file_path)?;

    println!("Found the following Binary Packages:");
    
    for (index, paragraph) in paragraphs.iter().enumerate() {
        if index > 0 {
            if let Some(package_name) = paragraph.fields.get("Package") {
                println!("- {}", package_name);
            }
        }
    }

    Ok(())
}
use std::env;
use std::process;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;

// TODO: Be more thorough here, check that argument 2 is a valid path
fn check_args(args: &Vec<String>) -> bool {
    if args.len() <= 1 {
        return false
    } else if Path::new(args[1].as_str()).exists() {
        return true;
    } else {
        eprintln!("Error: No file found at path {}", args[1]);
        process::exit(1);
    }
}

fn parse_marker_line(line: &String) -> String {
    // we don't want to do anything with empty lines or the header of the csv
    if line.contains("\"#\",\"Reel\",\"Match\"") || line.is_empty() {
        return String::new();
    }
    let marker_data: Vec<&str> = line.split(",").collect();

    let timestamp: &str = marker_data[6];

    let timestamp_data: Vec<&str> = timestamp.split(":").collect();

    let mut additional_string: String = String::new();

    if timestamp_data[0].trim() != "\"00" {
        additional_string.push_str(format!("{}:", timestamp_data[0].get(1..3).unwrap()).as_str());
    }
    let minute_slice: &str = timestamp_data[1];
    let seconds_slice: &str = timestamp_data[2];
    let name_len: usize = marker_data[marker_data.len() - 3].len();
    let name_slice: &str = marker_data[marker_data.len() - 3].get(1..name_len-1).unwrap();
    format!("{}{:02}:{:02} {}\n", additional_string, minute_slice, seconds_slice, name_slice)
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let mut final_string: String = String::new();
    if check_args(&args) {
        let path = &args[1];
        let file: File = File::open(path)?;
        let reader: BufReader<File> = BufReader::new(file);

        for line in reader.lines() {
            let line: String = line?;
            final_string.push_str(&parse_marker_line(&line));
        }

        let path: &str = "results.txt";
        let mut output: File = File::create(path)?;
        let _ = write!(output, "{}", final_string);
        return Ok(());
    }

    println!("Paste davinci markers csv export string below: ");
    let mut input: String = String::new();

    while input.trim() != "end" {
        input.clear();
        io::stdin().read_line(&mut input)?;
        if input.trim().is_empty() || input.trim() == "end" {
            continue;
        }
        
        final_string.push_str(&parse_marker_line(&input));
    }

    let path: &str = "results.txt";
    let mut output: File = File::create(path)?;
    let _ = write!(output, "{}", final_string);

    Ok(())
}

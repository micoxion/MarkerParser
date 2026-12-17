use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;
use std::process;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value_t = "results.txt".to_string())]
    output_file: String,

    #[arg(short, long, default_value_t = "".to_string())]
    target: String,
}

fn check_args(args: &Args) -> bool {
    if args.target.is_empty() {
        return false;
    }
    if Path::new(&args.target).exists() {
        return true;
    }
    else {
        eprint!("Error: No file found at path {}", args.target);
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

    // don't include the hour if its 00, this is just a style choice by me more than anything
    if timestamp_data[0].trim() != "\"00" {
        additional_string.push_str(format!("{}:", timestamp_data[0].get(1..3).unwrap()).as_str());
    }
    let minute_slice: &str = timestamp_data[1];
    let seconds_slice: &str = timestamp_data[2];
    let name_len: usize = marker_data[marker_data.len() - 3].len();
    let name_slice: &str = marker_data[marker_data.len() - 3]
        .get(1..name_len - 1)
        .unwrap();
    format!(
        "{}{:02}:{:02} {}\n",
        additional_string, minute_slice, seconds_slice, name_slice
    )
}

fn main() -> io::Result<()> {
    let args: Args = Args::parse();
    let mut final_string: String = String::new();

    // if a valid path is provided lets parse the .csv otherwise we ask for direct input from the user
    if check_args(&args) {
        let path: &String = &args.target;
        let file: File = File::open(path)?;
        let reader: BufReader<File> = BufReader::new(file);

        let csv_lines: io::Lines<BufReader<File>> = reader.lines();

        for line in csv_lines {
            let line: String = line?;
            let parsed_line: &String = &parse_marker_line(&line);

            final_string.push_str(parsed_line);
        }

        let mut output: File = File::create(args.output_file)?;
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
        let parsed_input: &String = &parse_marker_line(&input);
        
        final_string.push_str(parsed_input);
    }

    let mut output: File = File::create(args.output_file)?;
    let _ = write!(output, "{}", final_string);

    Ok(())
}

use std::{fs::File, fs::write, io::{self, Read, Write}, marker};

fn check_args(args: Vec<String>) -> bool {
    args.len() > 0 && args.len() < 2
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if check_args(args) {
        let file = File::open(args[0]);
        let reader = BufReader::new(file);

        for line in reader.lines() {
            
        }
    }

    println!("Paste davinci keyframe string below: ");
    let mut input: String = String::new();
    let mut final_string: String = String::new();


    //io::stdin().read_line(&mut input);

    while input.trim() != "end" {
        input.clear();
        io::stdin().read_line(&mut input)?;
        if input.trim().is_empty() || input.trim() == "end" {
            continue;
        }
        let marker_data: Vec<&str> = input.split(",").collect();

        let timestamp: &str = marker_data[6];

        let timestamp_data: Vec<&str> = timestamp.split(":").collect();

        if timestamp_data[0].trim() != "\"00" {
            final_string.push_str(format!("{}:", timestamp_data[0].get(1..3).unwrap()).as_str());
        }
        let minute_slice: &str = timestamp_data[1];
        let seconds_slice: &str = timestamp_data[2];
        let name_len: usize = marker_data[marker_data.len() - 3].len();
        let name_slice: &str = marker_data[marker_data.len() - 3].get(1..name_len-1).unwrap();
        final_string.push_str(format!("{:02}:{:02} {}\n", minute_slice, seconds_slice, name_slice).as_str());
    }

    let path: &str = "results.txt";
    let mut output: File = File::create(path)?;
    write!(output, "{}", final_string);

    println!("=======>\nLets see if we got that: {}\n<=======", final_string.trim());



    Ok(())
}

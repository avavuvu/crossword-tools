use std::env;
use crossword_tools::ipuz::{read_ipuz_file};
use serde_json::to_string_pretty;

fn main() {
    let args = env::args().collect::<Vec<_>>();
    if args.len() < 3 {
        panic!("Input path and output pth required!")
    }

    let input_path = &args[1];
    let output_path = &args[2];
    let crossword = read_ipuz_file(input_path.into());

    match crossword {
        Ok(crossword) => {
            let json = to_string_pretty(&crossword).unwrap();

            let _ = std::fs::write(output_path, json);
        }
        Err(e) => {
            eprintln!("{e}");
        }
    }    
}

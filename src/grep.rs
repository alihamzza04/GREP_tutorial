use std::{fs::File, io::{BufRead, BufReader, Write, stdin, stdout}};

use regex::Regex;
use termcolor::{Color, ColorChoice, ColorSpec, StandardStream, WriteColor};

pub struct Grep{}

impl Grep {

    fn highlight(&self, line: &str, regex: &Regex, stdout: &mut StandardStream) {
        let mut last_end = 0;
        for mat in regex.find_iter(line){
            let (start, end) = (mat.start(), mat.end());

            write!(stdout, "{}", &line[last_end..start]).unwrap();
            
            stdout.set_color(ColorSpec::new().set_fg(Some(Color::Yellow)).set_bold(true)).unwrap();

            write!(stdout, "{}", &line[start..end]).unwrap();
            stdout.reset().unwrap();

            last_end = end;
        }
        write!(stdout, "{}", &line[last_end..]).unwrap();

    }

    fn process(& self, regex: Regex, path: String){
        let file = File::open(path)
        .unwrap();

        let reader = BufReader::new(file);
        let mut stdout = StandardStream::stdout(ColorChoice::Always);
        for line in reader.lines(){
            let lines = line.unwrap();
            if regex.is_match(&lines){
                self.highlight(&lines, &regex, &mut stdout);
            }
        }
    }


    pub fn run(& self) {
        let stdin = stdin();
        let mut stdout = stdout();
        let mut input = String::new();

        loop{
            print!("\nCMD> ");
            stdout.flush().unwrap();
            input.clear();
            stdin.read_line(&mut input).unwrap();

            let args: Vec<&str> = input.trim().split_ascii_whitespace().collect();

            if args.is_empty(){
                continue;
            }

            if args[0] == "exit" {
                break;
            }

            if args.len() < 2 {
                eprint!("Usage: mygrep <pattern> file.extension"); // defining the usage
                continue;
            }

            let pattern = args[1];
            let regex = match Regex::new(pattern){
                Ok(re) => re,
                Err(e) => {
                    eprintln!("Invalid Pattern: {}", e);
                    continue;
                }
            };
            self.process(regex, args[2].to_string());
        }
    }
}
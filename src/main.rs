use anyhow::{Context,Result};
use clap::Parser;
use std::fs;
use std::io::{self,Read};
use wc_clone::{count_text,Counts};// 包名中连字符会变成下划线：wc-clone -> wc_clone



#[derive(Parser,Debug)]
#[command(name = "wc-clone", version, about = "A small wc clone in Rust")]
struct Args {
    #[arg(short = 'l', long)]
    lines: bool,

    #[arg(short = 'w', long)]
    words:bool,

    #[arg(short = 'c', long)]
    bytes: bool,

    #[arg(short = 'm', long)]
    chars: bool,
    
    #[arg(value_name = "FILE", num_args = 0..)]
    files: Vec<String>,
}


fn main() -> Result<()> {

    let args = Args::parse();

    let show_all = !(args.lines || args.words || args.bytes || args.chars);


    if args.files.is_empty() {
        let buf = read_stdin_to_string()?;
        let c = count_text(&buf);
        print_counts(&c, "-", &args, show_all);
        return  Ok(());
    }

    let mut total = Counts{lines: 0, words: 0, bytes: 0, chars: 0};

    for file in &args.files {
        let buf = if file ==  "-" {
            read_stdin_to_string()?
        } else {
            read_stdin_to_string_lossy(file)?
        };

        let c = count_text(&buf);
        print_counts(&c, file, &args, show_all);

        total.lines += c.lines;
        total.words += c.words;
        total.bytes += c.bytes;
        total.chars += c.chars;
    }

    if args.files.len() > 1 {
        print_counts(&total, "total", &args, show_all);
    }

    Ok(())


}


fn read_stdin_to_string() -> Result<String> {
    let mut s = String::new();
    io::stdin().read_to_string(&mut s)?;
    Ok(s)
}

fn print_counts(c: &Counts, label: &str, args: &Args, show_all:bool) {
    if show_all {
        println!("{:>8} {:>8} {:>8} {}", c.lines, c.words, c.bytes, label)
    } else {
        let mut cols = Vec::new();

        if args.lines { cols.push(format!("{:>8}", c.lines));}
        if args.words { cols.push(format!("{:>8}", c.words));}
        if args.bytes { cols.push(format!("{:>8}", c.bytes));}
        if args.chars { cols.push(format!("{:>8}", c.chars));}

        println!("{} {}", cols.join(" "),label);
    }
}

fn read_stdin_to_string_lossy(path: &str) -> Result<String> {
    let bytes = fs::read(path).with_context(||format!("Failed reading {}", path))?;
    Ok((String::from_utf8_lossy(&bytes)).into_owned())
}
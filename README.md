# wc-clone (Rust)


`wc-clone` is a simple **Rust CLI practice project**, inspired by the Unix `wc` (word count) command.  
It was built for learning purposes only.

### Features
- Count **lines**, **words**, **bytes**, and **characters**  
- Support **multiple files** and **stdin (`-`)**  
- Command-line options with [clap](https://github.com/clap-rs/clap)  
- Error handling with [anyhow](https://github.com/dtolnay/anyhow)  

### Usage
```bash
# Count lines, words, bytes (default)
cargo run -- file.txt

# Only count lines
cargo run -- -l file.txt

# Multiple files + total
cargo run -- -l -w file1.txt file2.txt

# From stdin
echo "hello world" | cargo run -- -w -

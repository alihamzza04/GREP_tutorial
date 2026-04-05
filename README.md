# Rust Grep Tutorial Project

A simple command-line grep implementation built with Rust to help developers learn fundamental concepts.

## What You'll Learn

### 🦀 **Rust Fundamentals**
- **Structs and Methods**: How to define and implement custom data structures
- **Error Handling**: Using `Result` and `match` for robust error management
- **String Manipulation**: Working with `String`, `&str`, and text processing
- **File I/O**: Reading files and handling standard input/output streams

### 🔍 **Regular Expressions**
- **Pattern Matching**: Creating and using regex patterns with the `regex` crate
- **Text Searching**: Finding patterns within strings and files
- **Validation**: Handling invalid regex patterns gracefully

### 🖥️ **Command-Line Interface (CLI)**
- **Interactive Loops**: Building responsive command-line applications
- **Argument Parsing**: Processing user input and commands
- **User Experience**: Adding colored output and proper formatting

### 🛠️ **Project Structure**
- **Modular Design**: Organizing code into separate modules (`main.rs`, `grep.rs`)
- **Dependency Management**: Using `Cargo.toml` for external crates
- **Best Practices**: Writing clean, maintainable Rust code

## Key Concepts Demonstrated

### 1. **Error Handling**
```rust
let regex = match Regex::new(pattern){
    Ok(re) => re,
    Err(e) => {
        eprintln!("Invalid Pattern: {}", e);
        continue;
    }
};
```

### 2. **Interactive CLI Design**
```rust
loop {
    print!("\nCMD> ");
    stdout.flush().unwrap();
    // Process user input...
}
```

### 3. **Text Processing Pipeline**
- Input validation → Pattern compilation → File reading → Pattern matching → Output formatting

### 4. **Colored Terminal Output**
- Using `crossterm` for highlighting matched text
- Improving user experience with visual feedback

## Project Structure
```
GREP_tutorial/
├── src/
│   ├── main.rs      # Entry point
│   ├── grep.rs      # Core grep functionality
│   └── dumb.txt     # Sample test file
├── Cargo.toml       # Dependencies
└── README.md        # This file
```

## Usage Examples
```bash
cargo run --quiet
CMD> mygrep unix src/dumb.txt
unix is great os.unix is opensource.unix is free os.Learn unix .unix is a powerful.
CMD> exit
```

## Next Steps for Learning

### 🚀 **Enhancements to Try**
- Add support for multiple files
- Implement case-insensitive search
- Add line numbers to output
- Support recursive directory search
- Add more regex options (word boundaries, etc.)

### 📚 **Related Concepts to Explore**
- **File System Operations**: Directory traversal, file filtering
- **Advanced Regex**: Lookaheads, lookbehinds, capture groups
- **CLI Frameworks**: Using `clap` or `structopt` for argument parsing
- **Testing**: Writing unit tests for the grep functionality
- **Performance**: Optimizing for large files

### 🎯 **Real-World Applications**
- Log file analysis
- Code search tools
- Text data processing
- Configuration file parsing
- Build system tools

## Prerequisites
- Basic Rust knowledge (variables, functions, control flow)
- Understanding of regular expressions
- Familiarity with command-line tools

## Dependencies
- `regex`: For pattern matching
- `crossterm`: For colored terminal output

---

**This project serves as an excellent stepping stone from basic Rust to building practical command-line tools.**

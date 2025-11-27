# {{ project_name }} - Professional CLI Tool

A production-ready command-line tool template with:
- **Argument Parsing**: Type-safe CLI with Clap
- **Colored Output**: Terminal colors and styling
- **Progress Indicators**: Visual feedback for long operations
- **Error Handling**: Comprehensive error messages
- **Interactive Mode**: REPL-style interaction
- **File Processing**: Walk directories and process files
- **Structured Output**: JSON and text formats

## Installation

### From Source

```bash
git clone https://github.com/{{ author_github }}/{{ project_name }}.git
cd {{ project_name }}
cargo install --path .
```

### Build

```bash
cargo build --release
./target/release/{{ bin_name }} --help
```

## Usage

### Available Commands

#### Process Files
```bash
{{ bin_name }} process --input ./data --output ./output --pattern "*.txt" --recursive
```

Options:
- `--input <PATH>`: Input directory path (required)
- `--output <PATH>`: Output directory path (required)
- `--pattern <PATTERN>`: File pattern to match (default: "*")
- `--recursive`: Process subdirectories recursively

#### Analyze Files
```bash
{{ bin_name }} analyze /path/to/file-or-directory --format json
```

Options:
- `<PATH>`: File or directory to analyze (required)
- `--format <FORMAT>`: Output format: `json` or `text` (default: text)

#### Show Configuration
```bash
{{ bin_name }} config --all
```

#### Interactive Mode
```bash
{{ bin_name }} interactive
# or just: {{ bin_name }}
```

### Global Options

- `--config <PATH>`: Load configuration from file
- `--verbose`: Enable verbose output
- `--help`: Show help message
- `--version`: Show version

### Examples

**Process all text files recursively:**
```bash
{{ bin_name }} process \
  --input ./documents \
  --output ./processed \
  --pattern "*.txt" \
  --recursive
```

**Analyze a directory and output JSON:**
```bash
{{ bin_name }} analyze . --format json | jq '.file_count'
```

**Verbose mode:**
```bash
{{ bin_name }} -v process --input . --output ./out
```

## Project Structure

```
{{ project_name }}/
├── src/
│   ├── main.rs           # Entry point and command handlers
│   ├── cli.rs            # CLI module structure
│   └── utils.rs          # Utility functions
├── Cargo.toml            # Dependencies and metadata
├── .gitignore           # Git ignore rules
├── README.md            # This file
└── LICENSE              # MIT License
```

## Features

### Argument Parsing with Clap

The tool uses Clap's derive macros for type-safe argument parsing:

```rust
#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Process { ... },
    Analyze { ... },
}
```

### Colored Output

Terminal-friendly colored output using the `colored` crate:

```rust
println!("{}", "Success!".green());
println!("{}", "Warning".yellow());
println!("{}", "Error".red());
```

### Progress Indication

Visual progress bars for long-running operations:

```rust
let progress = ProgressBar::new(100);
progress.inc(1);
progress.finish_and_clear();
```

### Error Handling

Comprehensive error handling with `anyhow`:

```rust
fn process_file(path: &Path) -> Result<()> {
    let content = fs::read_to_string(path)?;
    // Process...
    Ok(())
}
```

### File Operations

Utilities for finding and processing files:

```rust
// Non-recursive search
find_files(&path, "*.txt")?

// Recursive search
find_files_recursive(&path, "*.txt")?

// Analyze path
analyze_path(&path)?
```

## Development

### Building

```bash
# Debug build
cargo build

# Release build with optimizations
cargo build --release
```

### Testing

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_glob_to_regex
```

### Code Quality

```bash
# Format code
cargo fmt

# Check formatting
cargo fmt -- --check

# Lint with clippy
cargo clippy -- -D warnings

# Generate documentation
cargo doc --open
```

## Configuration

### Environment Variables

- `RUST_LOG`: Set log level (debug, info, warn, error)
- `{{ project_name | SCREAMING_SNAKE_CASE }}_CONFIG`: Configuration file path

### Config File Format

Create a config file (e.g., `config.json`):

```json
{
  "default_pattern": "*.rs",
  "recursive": true,
  "output_format": "json"
}
```

Use it:
```bash
{{ bin_name }} --config config.json process --input . --output ./out
```

## Architecture

### Module Organization

**main.rs**: Entry point, argument parsing, command dispatch
- `Cli` struct with Clap derive macros
- `Commands` enum for subcommand routing
- Handler functions: `cmd_process`, `cmd_analyze`, etc.

**cli.rs**: Public API for CLI commands
- Re-exports command handlers
- Clean separation of concerns

**utils.rs**: Utility functions
- `find_files()`: Non-recursive file search
- `find_files_recursive()`: Recursive file search
- `process_content()`: File content processing
- `analyze_path()`: Path analysis and statistics
- `format_size()`: Human-readable byte formatting
- `glob_to_regex()`: Convert glob patterns to regex

### Error Handling

All functions use `Result<T>` from `anyhow`:
- Automatic error propagation with `?` operator
- Context preservation through error chains
- User-friendly error messages

### Color Management

Using the `colored` crate for terminal colors:
- `.red()`, `.green()`, `.yellow()`, `.cyan()`, `.bright_*()` methods
- Automatic detection of terminal capabilities
- Windows terminal support

## Performance Considerations

### Release Build Optimizations

The `Cargo.toml` includes optimizations for release builds:
```toml
[profile.release]
opt-level = 3      # Maximum optimization
lto = true         # Link-time optimization
strip = true       # Strip symbols
```

### Parallel Processing

For processing multiple files:
```rust
use rayon::prelude::*;

files.par_iter().for_each(|file| {
    // Process file in parallel
});
```

(Add `rayon = "1.7"` to `Cargo.toml` if needed)

## Security Considerations

- **Path Traversal**: Validate user-provided paths
- **File Permissions**: Check file access before processing
- **Command Injection**: Never pass user input to shell
- **Resource Limits**: Set limits on directory recursion depth
- **Sensitive Data**: Don't log sensitive information

## Deployment

### Building Distributable Binary

```bash
# For macOS
cargo build --release --target x86_64-apple-darwin

# For Linux
cargo build --release --target x86_64-unknown-linux-gnu

# For Windows
cargo build --release --target x86_64-pc-windows-msvc
```

### Creating Man Pages

Use `clap_complete` to generate shell completions:

```bash
cargo build --release
./target/release/{{ bin_name }} --generate-shell-completion bash > {{ bin_name }}.bash
```

### Publishing to crates.io

1. Update version in `Cargo.toml`
2. Add relevant documentation
3. Run `cargo test`
4. Publish: `cargo publish`

## Troubleshooting

### Command Not Found After Installation

Ensure `~/.cargo/bin` is in your `$PATH`:
```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

### Permission Denied

Make sure the binary is executable:
```bash
chmod +x /path/to/{{ bin_name }}
```

### File Pattern Not Matching

Glob patterns are converted to regex. Test your pattern:
```bash
{{ bin_name }} analyze . --format json | jq '.file_count'
```

### Out of Memory on Large Directories

For very large directory trees, consider:
- Reducing recursion depth
- Processing in batches
- Using streaming processing

## Next Steps

1. **Add Subcommands**: Add more specialized commands
2. **Configuration Files**: Implement config file parsing
3. **Plugin System**: Allow loading external plugins
4. **Performance**: Add parallel processing with rayon
5. **Documentation**: Generate man pages and shell completions
6. **Testing**: Add comprehensive integration tests
7. **Logging**: Add structured logging with tracing
8. **Updates**: Implement auto-update mechanism

## Common Extensions

### Add Database Support
```toml
sqlx = "0.7"
tokio = { version = "1", features = ["full"] }
```

### Add HTTP Client
```toml
reqwest = { version = "0.11", features = ["json"] }
```

### Add YAML Support
```toml
serde_yaml = "0.9"
```

### Add Parallelization
```toml
rayon = "1.7"
```

## License

MIT License - see LICENSE file

## Support

For issues, questions, or contributions:
1. Check the help: `{{ bin_name }} --help`
2. Review examples above
3. Check source code documentation: `cargo doc --open`
4. Open an issue on GitHub

## Changelog

### 0.1.0 (Initial Release)
- Basic CLI structure
- Process command for file operations
- Analyze command for statistics
- Interactive mode
- Config support
- Colored output

---

Made with ❤️ by [{{ author }}](https://github.com/{{ author_github }})

use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;
use indicatif::ProgressBar;
use std::fs;
use std::path::PathBuf;

mod cli;
mod utils;

use cli::*;

/// {{ short_desc }}
#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    /// Optional config file
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// Increase logging verbosity
    #[arg(short, long)]
    verbose: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Process files in a directory
    Process {
        /// Input directory path
        #[arg(short, long)]
        input: PathBuf,

        /// Output directory path
        #[arg(short, long)]
        output: PathBuf,

        /// File pattern to match (e.g., "*.txt")
        #[arg(short, long, default_value = "*")]
        pattern: String,

        /// Recursive processing
        #[arg(short, long)]
        recursive: bool,
    },

    /// Analyze files
    Analyze {
        /// File or directory to analyze
        path: PathBuf,

        /// Output format (json, text)
        #[arg(short, long, default_value = "text")]
        format: String,
    },

    /// Show configuration
    Config {
        /// Show all settings
        #[arg(short, long)]
        all: bool,
    },

    /// Run in interactive mode
    Interactive,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Setup verbosity
    if cli.verbose {
        println!("{}", "Verbose mode enabled".bright_black());
    }

    // Load config if provided
    if let Some(config_path) = cli.config {
        if cli.verbose {
            println!("{} {}", "Loading config from:".cyan(), config_path.display());
        }
        // Config loading logic here
    }

    match cli.command {
        Some(Commands::Process {
            input,
            output,
            pattern,
            recursive,
        }) => {
            cmd_process(input, output, pattern, recursive, cli.verbose)?;
        }
        Some(Commands::Analyze { path, format }) => {
            cmd_analyze(path, format, cli.verbose)?;
        }
        Some(Commands::Config { all }) => {
            cmd_config(all)?;
        }
        Some(Commands::Interactive) => {
            cmd_interactive()?;
        }
        None => {
            // Default interactive mode
            cmd_interactive()?;
        }
    }

    Ok(())
}

fn cmd_process(
    input: PathBuf,
    output: PathBuf,
    pattern: String,
    recursive: bool,
    verbose: bool,
) -> Result<()> {
    println!("{}", "Processing files...".bright_cyan());

    if !input.exists() {
        return Err(anyhow::anyhow!("Input path does not exist: {}", input.display()));
    }

    if !output.exists() {
        fs::create_dir_all(&output)?;
        if verbose {
            println!("{} {}", "Created output directory:".green(), output.display());
        }
    }

    let files = if recursive {
        utils::find_files_recursive(&input, &pattern)?
    } else {
        utils::find_files(&input, &pattern)?
    };

    let progress = ProgressBar::new(files.len() as u64);
    progress.set_style(
        indicatif::ProgressStyle::default_bar()
            .template("[{bar:40.cyan/blue}] {pos}/{len}")
            .unwrap(),
    );

    for file in files {
        if verbose {
            println!("{} {}", "Processing:".cyan(), file.display());
        }

        // Process each file
        let content = fs::read_to_string(&file)?;
        let processed = utils::process_content(&content);

        let output_file = output.join(file.file_name().unwrap());
        fs::write(&output_file, processed)?;

        progress.inc(1);
    }

    progress.finish_and_clear();
    println!(
        "{}",
        format!("✓ Processing complete!", "green").green()
    );

    Ok(())
}

fn cmd_analyze(path: PathBuf, format: String, verbose: bool) -> Result<()> {
    if !path.exists() {
        return Err(anyhow::anyhow!("Path does not exist: {}", path.display()));
    }

    println!("{}", "Analyzing...".bright_cyan());

    if verbose {
        println!("{} {}", "Path:".cyan(), path.display());
        println!("{} {}", "Format:".cyan(), format);
    }

    let stats = utils::analyze_path(&path)?;

    match format.as_str() {
        "json" => {
            println!("{}", serde_json::to_string_pretty(&stats)?);
        }
        _ => {
            println!("{} {}", "Files:".cyan(), stats.file_count);
            println!("{} {}", "Directories:".cyan(), stats.dir_count);
            println!("{} {}", "Total size:".cyan(), utils::format_size(stats.total_size));
        }
    }

    Ok(())
}

fn cmd_config(all: bool) -> Result<()> {
    println!("{}", "Configuration".bright_cyan());
    println!("{} {}", "Version:".green(), env!("CARGO_PKG_VERSION"));
    println!("{} {}", "Name:".green(), env!("CARGO_PKG_NAME"));

    if all {
        println!("{} {}", "Authors:".green(), env!("CARGO_PKG_AUTHORS"));
        println!("{} {}", "Description:".green(), env!("CARGO_PKG_DESCRIPTION"));
    }

    Ok(())
}

fn cmd_interactive() -> Result<()> {
    println!("{}", "{{ project_name }} - Interactive Mode".bright_cyan());
    println!();
    println!("{}", "Available commands:".cyan());
    println!("  {} - Process files", "process".yellow());
    println!("  {} - Analyze files", "analyze".yellow());
    println!("  {} - Show configuration", "config".yellow());
    println!("  {} - Exit", "exit".yellow());
    println!();

    loop {
        print!("{} ", ">".bright_cyan());
        std::io::Write::flush(&mut std::io::stdout())?;

        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;
        let input = input.trim();

        match input {
            "exit" | "quit" => break,
            "config" => {
                cmd_config(false)?;
            }
            _ => {
                println!("{}", "Unknown command. Try 'exit' to quit.".yellow());
            }
        }
    }

    println!("{}", "Goodbye!".bright_green());
    Ok(())
}

use clap::Parser;

// Argument parser definition
#[derive(Parser, Debug)]
#[command(version, about, styles=clap_cargo::style::CLAP_STYLING)]
struct CliArgs {}

// Entry point
fn main() {
    // Parse arguments
    CliArgs::parse();
}

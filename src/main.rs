use clap::Parser;

// Argument parser definition
#[derive(Parser, Debug)]
#[command(version, about="Shell configuration helper", styles=clap_cargo::style::CLAP_STYLING)]
struct CliArgs {}

// Entry point
fn main() {
    // Parse arguments
    CliArgs::parse();
}

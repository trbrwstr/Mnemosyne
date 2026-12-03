use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.is_empty() || (args.len() == 1 && args[0] == "--help") {
        println!("Mnemosyne: Phase 0 scaffold\nUsage: mnemosyne [--help | --version]");
        ExitCode::SUCCESS
    } else if args.len() == 1 && args[0] == "--version" {
        println!("{} {}", mnemosyne_core::NAME, mnemosyne_core::VERSION);
        ExitCode::SUCCESS
    } else {
        eprintln!("Unsupported arguments. Use --help.");
        ExitCode::from(2)
    }
}

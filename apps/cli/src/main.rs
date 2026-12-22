fn main() {
    if let Err(error) = animelist_cli::cli::run::run() {
        eprintln!("{error:#}");
        std::process::exit(1);
    }
}

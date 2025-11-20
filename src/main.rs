use clap::Parser;
use tracing::error;

#[derive(Parser)]
#[command(name = "lunaris")]
#[command(about = "Lunaris Video Editor", long_about = None)]
struct Cli {
    // Add args later as needed
}

fn main() {
    // Initialize basic logging for the wrapper
    tracing_subscriber::fmt::init();

    let _cli = Cli::parse();

    #[cfg(feature = "full")]
    {
        use lunaris_runtime::run;
        if let Err(e) = run() {
            error!("Lunaris exited with error: {e}");
            std::process::exit(1);
        }
    }

    #[cfg(not(feature = "full"))]
    {
        error!("lunaris is not installed on this system!");
        std::process::exit(1);
    }
}

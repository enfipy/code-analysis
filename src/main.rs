use clap::{Parser, Subcommand};
use code_analysis::generate::{GenerateMode, generate_metrics};
use code_analysis::helpers::{summarize, summarize_values};
use code_analysis::serve::write_report_and_serve;
use std::path::PathBuf;

/// CLI to generate metrics or serve a report
#[derive(Parser, Debug)]
#[clap(
    name = "code-analysis",
    version,
    about = "Generate JSON metrics for Rust files, and serve an HTML report"
)]
struct Cli {
    #[clap(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Generate JSON metrics
    Gen {
        /// Input directory to scan recursively
        #[clap(long, short = 'i', value_parser)]
        input: PathBuf,
        /// Output directory where JSON files will be written
        #[clap(long, short = 'o', value_parser)]
        output: PathBuf,
        /// Pretty-print JSON output
        #[clap(long)]
        pretty: bool,
    },
    /// Analyze, generate report, serve it, and open in browser
    Serve {
        /// Source directory to scan recursively
        #[clap(long, short = 's', value_parser)]
        sources: Option<PathBuf>,
        /// Metrics directory to scan recursively
        #[clap(long, short = 'm', value_parser)]
        metrics: Option<PathBuf>,
        /// Port to bind the server to (defaults to random)
        #[clap(long, short = 'p', value_parser)]
        port: Option<u16>,
        /// Open the report in the browser
        #[clap(long)]
        open: bool,
    },
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Gen {
            input,
            output,
            pretty,
        } => {
            generate_metrics(
                &input,
                GenerateMode::ToFiles {
                    output_dir: &output,
                    pretty,
                },
            )
            .unwrap();
        }
        Commands::Serve {
            sources,
            metrics,
            port,
            open,
        } => {
            let rows = if let Some(metrics_dir) = metrics {
                match summarize(&metrics_dir).await {
                    Ok(rows) => rows,
                    Err(err) => {
                        eprintln!("{}", err);
                        std::process::exit(1);
                    }
                }
            } else {
                let src_dir = sources.unwrap_or_else(|| PathBuf::from("."));
                match generate_metrics(&src_dir, GenerateMode::Return) {
                    Ok(Some(units)) => match summarize_values(units) {
                        Ok(rows) => rows,
                        Err(err) => {
                            eprintln!("{}", err);
                            std::process::exit(1);
                        }
                    },
                    Ok(None) => {
                        eprintln!(
                            "No metrics were generated from sources at {}",
                            src_dir.display()
                        );
                        std::process::exit(1);
                    }
                    Err(err) => {
                        eprintln!("{}", err);
                        std::process::exit(1);
                    }
                }
            };
            if let Err(err) = write_report_and_serve(rows, port, open).await {
                eprintln!("{}", err);
                std::process::exit(1);
            }
        }
    }
}

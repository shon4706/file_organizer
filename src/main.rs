use anyhow::Result;
use clap::Parser;
use file_organizer::{
    cli::Cli,
    organizer::{organize_directory, undo_organization},
};

fn main() -> Result<()> {
    let cli = Cli::parse();

    println!("\nFile Organizer v{}", env!("CARGO_PKG_VERSION"));
    println!("----------------------------------------");

    if cli.undo {
        println!("Operation : Undo\n");

        let report = undo_organization(&cli.directory)?;

        println!("\n----------------------------------------");
        println!("Status    : Restoration completed");
        println!("Restored  : {}", report.restored);
        println!("Skipped   : {}", report.skipped);
        println!("----------------------------------------");
    } else {
        println!("Operation : Organize");
        println!(
            "Mode      : {}\n",
            if cli.dry_run { "Dry run" } else { "Execution" }
        );

        let report = organize_directory(&cli.directory, cli.dry_run)?;

        println!("\n----------------------------------------");
        println!(
            "Status    : {}",
            if cli.dry_run {
                "Preview completed"
            } else {
                "Organization completed"
            }
        );
        println!("Processed : {}", report.processed);
        println!("Skipped   : {}", report.skipped);
        println!("----------------------------------------");
    }

    Ok(())
}

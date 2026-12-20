#[allow(unused_imports)]
use anyhow::Context;
use clap::Parser;
use jangle::TrueRootSheet;
#[allow(unused_imports)]
use jangle::{
	DotPath,
	dot_path::{BranchTarget, DataTarget, PositionedRoot, TrueRoot},
};
use ron::ser::PrettyConfig;

use crate::command::{Cli, Commands};

mod command;
mod dir;

fn main() -> anyhow::Result<()> {
	#[allow(unused_variables)]
	let pretty_config = PrettyConfig::new().compact_arrays(true);

	//

	let cli = Cli::parse();

	// You can check for the existence of subcommands, and if found use their
	// matches just as you would the top level cmd
	match cli.command {
		Commands::New { path } => {
			if !path
				.try_exists()
				.expect("Can't check if file at path exists for whatever reason.")
			{
				TrueRootSheet::default().save(&path).unwrap();

				println!("Created sheet.")
			} else {
				println!("Please do not try to overwrite an already existing file.")
			}
		}
		#[allow(unused_variables)]
		Commands::Sheet {
			sheet_path,
			command,
		} => {
			//

			match command {
				#[allow(unused_variables)]
				command::SheetCommands::NewBranch {
					branch_path,
					create_supporting,
					ignore_copy,
					clear_copy,
				} => {
					//
				}
				#[allow(unused_variables)]
				command::SheetCommands::NewData { data_path } => {
					//
				}
			}
		}
	}
	Ok(())
}

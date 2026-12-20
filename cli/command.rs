use std::path::PathBuf;

use clap::{Parser, Subcommand};
use jangle::dot_path::DataTarget;
#[allow(unused_imports)]
use jangle::{
	DotPath,
	dot_path::{BranchTarget, TrueRoot},
};

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
	#[command(subcommand)]
	pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
	/// Creates a new sheet.
	New {
		/// The path to create the new sheet.
		path: PathBuf,
	},

	/// Does something with the sheet.
	Sheet {
		/// Path to the sheet that will be used.
		/// Working sheet will be used if this is unset.
		#[arg(short = 'p', long)]
		sheet_path: Option<PathBuf>,

		#[command(subcommand)]
		command: SheetCommands,
	},
}

#[derive(Subcommand)]
pub enum SheetCommands {
	/// Creates a new branch based at the specified path.
	/// Will throw an error if either the supporting branch doesn't exist or you are trying to make a branch that already exists.
	NewBranch {
		/// Path to the new branch.
		branch_path: DotPath<TrueRoot, BranchTarget>,

		/// If this is enabled then when no supporting branch is found instead of throwing an error
		/// it will simply generate all needed branches.
		#[arg(short = 'a', long)]
		create_supporting: bool,

		/// If this is enabled if there is a copy branch instead of throwing an error it will simply
		/// fail silently.
		#[arg(short, long)]
		ignore_copy: bool,

		/// If this is enabled and you attempt to create a duplicate branch it will simply clear the
		/// branch. I recommend that you don't use this unless you know you should.
		#[arg(long)]
		clear_copy: bool,
	},

	/// Creates a new data thingy. Will throw an error if the branch doesn't exist or if there is
	/// already data there.
	NewData {
		/// Path to the new data.
		data_path: DotPath<TrueRoot, DataTarget>,
		// TODO: Add everything that I added to NewBranch here as well. I am to lazy to do it right now.
	},
}

use acta::repository;
use clap::{Parser, Subcommand};

pub fn parse_args() -> Args {
    Args::parse()
}

pub fn handle_command(command: Commands) {
    match command {
        Commands::List { completed, pending } => {
            let todos = repository.load();
            println!("Listing todos, completed {completed} pending {pending}")
        }
        Commands::Add { todo } => {
            println!("Adding a todo: {todo}")
        }
        Commands::Complete { id } => {
            println!("Completing todo {id}")
        }
        Commands::Edit { id, todo } => {
            println!("Editing todo {id} with {todo}")
        }
        Commands::Delete { id } => {
            println!("Deleting todo {id}")
        }
        Commands::Export {} => {
            println!("Exporting")
        }
    }
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    List {
        #[arg(short, long, default_value_t = false, conflicts_with = "pending")]
        completed: bool,

        #[arg(short, long, default_value_t = false, conflicts_with = "completed")]
        pending: bool,
    },
    Add {
        #[arg(index = 1)]
        todo: String,
    },
    Complete {
        #[arg(index = 1)]
        id: u64,
    },
    Edit {
        #[arg(short, long)]
        id: u64,

        #[arg(short, long)]
        todo: String,
    },
    Delete {
        #[arg(index = 1)]
        id: u64,
    },
    Export {},
}

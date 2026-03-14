# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Acta is a todo list application built in Rust with both CLI and TUI interfaces. The project uses:
- `clap` for CLI argument parsing
- `serde/serde_json` for serialization
- `thiserror` for error handling
- File-based persistence (JSON stored in `~/.acta`)

## Commands

### Build and Run
```bash
cargo build
cargo run
cargo run -- <subcommand>  # Run with CLI commands
```

### Testing
```bash
cargo test
cargo test -- --nocapture  # Show println! output
```

### Formatting and Linting
```bash
cargo fmt
cargo clippy
```

## Architecture

The codebase follows a layered architecture with clear separation of concerns:

### Core Modules

1. **model.rs** - Data structures
   - `Todo`: Core todo item with id, content, and state
   - `TodoState`: Enum for Pending/Completed states
   - All models are serializable via Serde

2. **persistence.rs** - Low-level file operations
   - `init()`: Creates `~/.acta` file in home directory
   - `read()`: Deserializes todos from JSON file
   - `write()`: Serializes and saves todos to file
   - Uses `ActaError` enum for error handling

3. **repository.rs** - Business logic layer (In Progress)
   - `TodoRepository`: In-memory representation with CRUD operations
   - Manages auto-incrementing IDs
   - Handles save-on-modify pattern
   - Currently incomplete - only implements `load()`, `add()`, and `complete()`

4. **cli.rs** - Command-line interface
   - `Commands` enum defines CLI subcommands: List, Add, Complete, Edit, Delete, Export
   - Currently prints stub messages; needs integration with repository layer

5. **main.rs** - Application entry point
   - Initializes persistence
   - Routes to CLI or TUI based on arguments
   - TUI not yet implemented

### Data Flow

The intended flow (partially implemented):
1. CLI parses arguments → Commands enum
2. Command handlers interact with TodoRepository
3. TodoRepository maintains in-memory state and calls persistence layer
4. Persistence layer reads/writes JSON to `~/.acta`

### Current State

The project is in early development:
- Persistence layer is complete
- Repository layer is partially implemented (missing helper methods like `find_mut()`, `next_id()`)
- CLI handlers are stubs that need repository integration
- TUI interface not started
- No tests written yet

## Error Handling

Use the `ActaError` enum from persistence module for all error handling. It supports:
- IO errors (file operations)
- Parse errors (JSON serialization)
- HomeDir errors (missing home directory)
- NotFound errors (todo lookup failures)
- InvalidTodo errors (validation failures)

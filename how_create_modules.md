# Creating a Module

This guide explains how to add a module to `Norton Commander` using the structure from `src/modules/example.rs`.

## 1. Choose where to put the module

Modules live in `src/modules/`. A simple module can be a single Rust file, such as `my_module.rs`. If it needs several files, create a directory with a `mod.rs` and the auxiliary files.

## 2. Declare the module

Add the module to `src/modules/mod.rs`. For a file named `my_module.rs`, include:

```rust
pub mod my_module;
```

This declaration makes the module part of the crate so it gets compiled.

## 3. Implement the `Module` trait

Import the trait and the registration macro:

```rust
use crate::modules::traits::{Module, ModuleRegistry};
use crate::register;
```

Create a struct to hold the module's state and implement a constructor that returns `Box<dyn Module>`. This constructor is used by the `register!` macro:

```rust
pub struct MyModule;

impl MyModule {
    pub fn new() -> Box<dyn Module> {
        Box::new(Self)
    }
}
```

Implement the trait's async methods:

```rust
#[async_trait::async_trait]
impl Module for MyModule {
    async fn init(&mut self, args: &[String]) {
        // Read and validate the arguments and prepare the module's state.
        let _ = args;
    }

    async fn run(&mut self) -> Result<(), String> {
        // Do the module's work.
        Ok(())
    }
}
```

`init` receives the arguments provided by the caller. In `Norton Commander`'s current flow, the slice includes the selected module name as its first element, followed by the command-line arguments. `run` returns `Ok(())` when execution finishes successfully, or `Err(message)` when it needs to report a failure.

## 4. Register the module

At the end of the module file, invoke `register!` with the type and the name that will be used to select it:

```rust
register!(MyModule, "my_module");
```

The name is the key the program uses to locate the module. For example, with this registration, the module is selected with `my_module`.

## 5. Build and run

Build the project:

```sh
cargo check
```

After it compiles, run the program passing the registered name and, if needed, the module's arguments:

```sh
cargo run -- my_module [arguments]
```

For a complete minimal example, see `src/modules/example.rs`.


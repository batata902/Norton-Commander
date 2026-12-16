# Norton Commander

**Norton Commander** is an open-source, community-built collection of offensive security modules and tools, written in Rust. Each tool is a self-contained module that plugs into a single command-line entry point, so you can run, combine and extend them with one consistent interface.

## Features

- **Modular by design** – every tool is a module implementing a common `Module` trait.
- **One entry point** – run any module by name: `cargo run -- <module> [arguments]`.
- **Async-first** – modules run on an async runtime, which suits network-heavy tasks.
- **Easy to extend** – adding a module takes one file and one `register!` line.
- **Community-driven** – contributions of new modules are welcome.

## Getting Started

### Requirements

- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain) and `cargo`

### Build

```sh
git clone https://github.com/batata902/Norton-Commander.git
cd Norton-Commander
cargo build --release
```

### Run a module

Pass the registered module name followed by its arguments:

```sh
cargo run -- <module_name> [arguments]
```

For example, to run the sample module:

```sh
cargo run -- example
```

## Project Structure

```text
Norton-Commander/
├── src/
│   └── modules/
│       ├── mod.rs        # module declarations
│       ├── traits.rs     # Module trait and registry
│       ├── example.rs    # minimal working module
│       └── ...           # native and community modules
├── how_create_modules.md
├── native_modules_documentation.md
└── README.md
```

## Documentation

| Document | Description |
| --- | --- |
| [`how_create_modules.md`](how_create_modules.md) | Step-by-step guide to creating and registering your own module. |
| [`native_modules_documentation.md`](native_modules_documentation.md) | Reference for the modules that ship with Norton Commander: purpose, arguments and usage. |

## Creating Your Own Module

A module is a Rust struct that implements the `Module` trait (`init` and `run`) and is registered with the `register!` macro:

```rust
register!(MyModule, "my_module");
```

After that, it can be run with `cargo run -- my_module [arguments]`.

The full walkthrough is in [`how_create_modules.md`](how_create_modules.md), and `src/modules/example.rs` is a minimal complete example.

## Native Modules

Norton Commander ships with a set of native modules. Their descriptions, arguments and usage examples are in [`native_modules_documentation.md`](native_modules_documentation.md).

## Contributing

Contributions are welcome.

1. Fork the repository.
2. Create a branch for your module or fix: `git checkout -b feature/my-module`.
3. Follow [`how_create_modules.md`](how_create_modules.md) to add your module.
4. Run `cargo check` and make sure everything compiles.
5. Open a pull request describing what the module does and how to use it.

Please document your module's arguments and behavior so others can use it safely.


## License

This project is licensed under the GNU General Public License (GPL).
You are free to use, study, modify, and redistribute this software under the terms and conditions of the GPL.
For more information, see the "LICENSE" (LICENSE) file included in this repository.

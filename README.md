# js-linter

A JavaScript linter written from scratch in Rust.

This is a learning project. The goal is to understand and hand-write every
part, from walking the file system to parsing and analysis, so it leans on the
standard library where a crate would be quicker.

## Status

Early days: it can't lint anything yet. It can find and read JavaScript files,
which completes the first milestone.

- [x] Read a file, reporting an error if it can't be read
- [x] Find `.js`, `.mjs` and `.cjs` files in a folder
- [x] Search subfolders, skipping `node_modules`, `.git`, `dist` and `build`
- [x] Report files and folders that can't be read, and carry on with the rest
- [x] Command line: print the path and byte count of every file found

The next milestone is a tokenizer for a small slice of JavaScript, enough for
`console.log("hi")`.

## Usage

```sh
cargo run -- <path>
```

`<path>` is a folder or a single file. For now, this prints the path and byte
count of each JavaScript file. Errors go to stderr, and the exit code is 1 if
anything couldn't be read. Symlinks inside a folder are not followed.

## How it will work

```text
read -> tokenize -> parse -> analyze -> walk and check -> report
```

The logic lives in a library crate (`src/lib.rs`). The binary (`src/main.rs`)
stays thin: it reads the arguments, calls the library, prints the results and
sets the exit code.

JSX and TypeScript are not supported.

## Development

You need a recent stable [Rust toolchain](https://rustup.rs) with support for
the 2024 edition (Rust 1.85 or later).

```sh
cargo test
cargo clippy --all-targets
cargo fmt
```

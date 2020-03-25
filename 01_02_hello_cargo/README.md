# Create a new project

Create a new rust project (cargo package):

```bash
cargo new hello_cargo
```

Creates a directory of the same name as the package (arbitrary). And populates it with a generic `Cargo.toml` configuration, as well as the appropriate directory structure and `.gitignore` of build output.

# Building and running

Build the binary, and gather dependences into `Cargo.lock` file:

```bash
cd hello_cargo
cargo build
```

Run the binary:

```bash
target/debug/hello_cargo
```

# More actions

Clean, re-build and run:

```bash
cargo clean && cargo run
```

Check compilation output without building the actual binaries (faster):

```bash
cargo check
```

Build a release binary

```bash
cargo build --release
```

# Dependencies

Building creates `Cargo.lock` which locks dependencies to the version used at build time.

Update dependencies:

```bash
cargo update
```

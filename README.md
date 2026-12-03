# Generate a Markdown API outline

Extract single-line public function declarations and their immediately preceding triple-slash documentation. Preserve source order and omit private declarations.

## Input

Provide Atto source on stdin. The supported declaration form starts with `pub fnc NAME(` and includes the signature on one line.

## Run

```sh
cargo run --locked < examples/input.txt
```

Expected stdout:

```text
# Public API

## add

```atto
pub fnc add(int x, int y): int
```

Add two amounts.
```

Run the tests with `cargo test --locked`.

## Current scope

This is a line-oriented outline generator for simple source. Multiline signatures, nested scope analysis and compiler-verified examples are future work.

## Input limits

Standard input is limited to 1 MiB.

Standalone block comments are skipped, including nested block comments.

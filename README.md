# word-counter

Small command-line tool to scan a local `files/` directory, list text-like files, and count words in a selected file.

## Features

- Scans `./files` and collects files with common text-like extensions (see `ALLOWED_EXTENSIONS` in `src/main.rs`).
- Interactive menu to list files and count words for a chosen file.
- Low-memory counting: reads files line-by-line using a buffered reader.

## Quickstart

1. Put one or more text-like files into the `files/` directory. An example file is included at `files/example.md`.
2. Build the project:

```bash
cargo build --release
```

3. Run the program:

```bash
cargo run --release
```

When the program runs you'll see a small menu:

- `1` — List discovered files
- `2` — Select a file by number and count words
- `q` — Quit

## How it works

- `src/main.rs` scans `./files` (using `std::fs::read_dir`) and stores paths with allowed extensions into an in-memory `Vec<PathBuf>`.
- Counting is done with a `BufReader` reading lines and splitting on whitespace (`split_whitespace`) to produce the word count.

Key functions in `src/main.rs`:

- `store_files` — scans a `ReadDir` and appends allowed files to the vector
- `list_files` — prints discovered files with index numbers
- `cout_words` — prompts for an index then calls the counter
- `count_words_of_file` — opens a file and sums words line-by-line

## Extensions

The allowed extensions are defined in `ALLOWED_EXTENSIONS` in `src/main.rs`. To support more file types, add extensions to that list.

## Notes

- Word counting uses simple whitespace tokenization. This is suitable for many plain-text files but may differ from natural-language tokenizers for special cases (punctuation, hyphenation, contractions, etc.).
- If you want recursive scanning or more advanced file filtering, the code can be extended in `store_files`.

## Development

Typical development workflow:

```bash
# build
cargo build

# run
cargo run

# run with release optimizations
cargo run --release
```

## Files

- `src/main.rs` — application source
- `Cargo.toml` — Cargo manifest
- `files/` — input files directory (place texts here)

## License

Add your license here (e.g. MIT, Apache-2.0) or a short note about licensing.

# Learning Rust

> **This is a personal learning project.** I use it to teach myself Rust. It is not a library or a finished course, and the code may be incomplete or wrong while I learn.

Small lessons for learning Rust by writing it. Each file tells you what to learn, shows the same idea in Python, and lists tasks. You write the code.

When a topic fades, reset it and do it again.

## Set up Rust

1. On a Mac, install Apple's command line tools (Rust needs them to build programs):
   ```sh
   xcode-select --install
   ```
2. Install Rust with `rustup`, the official installer:
   ```sh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
3. Open a new terminal and check it worked:
   ```sh
   rustc --version
   cargo --version
   ```

Update later with `rustup update`. For VS Code, install the **rust-analyzer** extension: it shows types and errors as you type.

## Compile and run: the basics

`rustc` is the compiler. `cargo` is the tool you'll use every day: it builds, runs, tests and manages libraries, like pip, venv and pytest in one.

| To do this | Run | Closest in Python |
|---|---|---|
| Compile one file by hand | `rustc hello.rs`, then `./hello` | `python hello.py` |
| Start a new project | `cargo new my_app` | creating a folder and `pyproject.toml` |
| Check for errors, without building a program (fastest) | `cargo check` | `mypy` |
| Build | `cargo build` | none |
| Build and run | `cargo run` | `python main.py` |
| Build a fast version | `cargo build --release` | none |
| Run tests | `cargo test` | `pytest` |
| Add a library | `cargo add <name>` | `pip install <name>` |
| Tidy the code layout | `cargo fmt` | `black .` |
| Get suggestions | `cargo clippy` | `ruff check` |
| Explain an error code | `rustc --explain E0382` | none |
| Open the standard library docs | `rustup doc --std` | docs.python.org |

- Built programs go in `target/`. It is safe to delete with `cargo clean`.
- `Cargo.toml` lists a project's name and libraries. `Cargo.lock` records the exact versions.
- Read compiler errors from the top. They usually say how to fix the problem.

## Do a lesson

Run these from the top folder of this project.

**Lesson 1: foundations.** Open a file in `01_foundations/src/bin/`, do the tasks, and run it:

```sh
cargo run --bin s01_variables_types
```

A blank lesson runs and prints nothing.

**Lesson 2: mini numpy.** Fill in the files in `02_mini_numpy/src/`, in order. Each step has its own tests, which won't compile until you've written what they use:

```sh
cargo test -p mini_numpy --test step1_array
```

After step 6, time your matrix multiplication:

```sh
cargo run --release -p mini_numpy --example timing
```

The Python examples in lesson 2 need numpy (`pip install numpy`).

## Progress

**01_foundations**
- [ ] s01 Variables and types
- [ ] s02 Functions
- [ ] s03 Control flow
- [ ] s04 Ownership
- [ ] s05 Borrowing and slices
- [ ] s06 Structs and methods
- [ ] s07 Enums and match
- [ ] s08 Option, Result and errors
- [ ] s09 Vec, String and HashMap
- [ ] s10 Traits and generics
- [ ] s11 Closures and iterators
- [ ] s12 Modules and tests

**02_mini_numpy**
- [ ] Step 1: the array struct
- [ ] Step 2: array, matrix, zeros, ones, eye
- [ ] Step 3: indexing, reshape, transpose
- [ ] Step 4: elementwise maths, sum, mean
- [ ] Step 5: random numbers
- [ ] Step 6: matrix multiplication, simple then fast

## Reset a topic

```sh
./reset.sh 01_foundations
```

It asks you to type `yes`. Your old code moves to a dated folder in `attempts/`, so you can compare later. Untick the progress list above yourself.

## Rust in Jupyter (optional)

Rust works in Jupyter through [evcxr](https://github.com/evcxr/evcxr):

```sh
brew install jupyter
rustup component add rust-src
cargo install --locked evcxr_jupyter
evcxr_jupyter --install
jupyter notebook
```

Then pick the Rust kernel. For a quick prompt like typing `python`, use `cargo install --locked evcxr_repl` and run `evcxr`.

It suits short experiments. Each cell is compiled, so it is slower than Python, and ownership can act a little differently between cells. Do the lessons in normal files.

## Add your own topic

1. Make a folder such as `03_my_topic/` with a `Cargo.toml` and blank lesson files.
2. Add it to `members` in the top `Cargo.toml`.
3. Copy the blank version to `templates/03_my_topic/` so `reset.sh` can restore it.

`tests/reset_test.sh` checks the reset script on a throwaway copy.

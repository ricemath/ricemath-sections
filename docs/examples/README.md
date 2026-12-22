# Examples files

Each public function has one examples file, `docs/examples/<name>.md`.
The website shows one page for each file.
The gate runs each example program and compares its output with the text in the file.

## Format

Use these headings exactly as written.

1. `# <name>`. Then write two to four sentences. Tell what the function is and what it does. Give its inputs with units and its result.
2. `## <Language>`. Write one section for each language, in this order: Rust, C, Python, JavaScript, Go, Perl, MATLAB, Excel, Excel XLL, Ada.
3. `### Get a result`. Write one sentence. Then write a run block and a `text output` block. The run block is a complete program with simple, realistic inputs. It prints the result.
4. `### Read an error`. Write one sentence that names the wrong input. Then write a run block that gives the bad input and prints the error kind and the input that it names. Then write its `text output` block.
   When the function returns a plain value and checks no input, it has no error. Then write the exact line `This function has no error result.` in the text between the title and the first language section. With this line, each language section has `### Get a result` and optionally `### Use f32`, and has no `### Read an error`. Without this line, the rule above applies.
5. `### Use f32`. Write this section only when the function accepts f32 and f64. Give the f32 call, a run block and a `text output` block.

The info string of a run block is the tag of its language:

| Language | Tag |
| --- | --- |
| Rust | `rust run` |
| C | `c run` |
| Python | `python run` |
| JavaScript | `js run` |
| Go | `go run` |
| Perl | `perl run` |
| MATLAB | `matlab run` (Octave runs it) |
| Excel | `excel run` |
| Excel XLL | `xll run` |
| Ada | `ada run` |

An Excel or Excel XLL run block holds one line: the cell and its formula, for example `A1: =POLYGON({0,0;100,0;100,10})`.
Its output block holds one line for each cell: the cell and the value that the cell shows.

Write all text in ASD-STE100. Put one idea in each sentence. Use the active voice and the simple present tense.
Use inputs that a user knows, for example a 100 mm by 200 mm rectangle.

Do not type an output by hand. Run the program and paste its output.

## How to run the checker

Run this command from the repository folder:

```sh
python3 -I tools/check_examples.py
```

The checker prints one line for each block: the file, the language, and PASS or FAIL.
A FAIL line gives the first line that is different.
The checker stops with exit status 1 when a block fails or a file does not follow the format.

The checker builds the crate's libraries with cargo before it runs the blocks.
It runs each program with the toolchain of the gate. It uses the folder `target/examples-check/` for its temporary files.
The gate has no Excel runtime. For an Excel or Excel XLL block, the checker runs the same call in Rust with the same inputs.
It shows an error as the add-in does: `#NUM!` for a wrong input and `#VALUE!` for other errors (Excel), and `#NUM!` for all errors (Excel XLL).

Other options:

- `--show` prints the actual output of each block.
- `--update` pastes the actual output into each output block. Read the change before you keep it.
- `--self-test` shows that a wrong output block fails and that a missing output block fails.

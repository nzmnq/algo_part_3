# Algorithms and data structures: laboratory works

Laboratory works for part 3 of the course, written in C, C++ and Rust. Each one is in its own folder with its own README, which has the task, the variant and an explanation of the solution.

## Labs

| Folder | Topic | Language |
| --- | --- | --- |
| [lab1](lab1) | Variables, arithmetic, comparison and the ternary operator | C |
| [lab2](lab2) | One-dimensional arrays and pointers | C |
| [lab3](lab3) | Arrays of string pointers, counting letters | C |
| [lab5](lab5) | Two-dimensional arrays and functions: cyclic shift of a matrix row | C++ |
| [lab6](lab6) | Strings: counting words | C++ |
| [lab7](lab7) | Functions and iteration: Fourier series | Rust |
| [lab8](lab8) | One-dimensional arrays: sum of fourth powers between the smallest negative and the largest positive element | Rust |
| [lab9](lab9) | Nested loops: operations on matrices and vectors | Rust |

There is no `lab4` folder because its C++ code was never committed. Lab 7 is a Rust version of the same task.

Labs 5 and 6 also contain the report as a `.docx` file.

## Running a lab

Go to the folder of the lab first, for example `cd lab1`.

Labs 1 to 3 have five programs each, `src/task_1.c` to `src/task_5.c`:

```bash
gcc -std=c11 -Wall -Wextra src/task_3.c -o main
./main
```

Labs 5 and 6:

```bash
clang++ -Wall -Wextra src/main.cpp -o main
./main
```

Labs 7 to 9:

```bash
rustc src/main.rs -o main
./main
```

`cargo run` works only in lab 7, because labs 8 and 9 have no `Cargo.toml`.

## History

Each lab was developed in its own branch and then imported here with its commits, so `git log` still shows the original history.

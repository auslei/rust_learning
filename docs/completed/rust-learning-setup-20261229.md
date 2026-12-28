# Rust learning project: setup

Status: approved 2026-12-29 (with two additions: Python equivalents, Rust setup in README)

Outcome: shipped 2026-12-29. Two lessons, reset script and README, all criteria met.

- **Motivation:** learn Rust by writing the code, and be able to wipe a topic and learn it again.
- **Goal:** two lessons that compile when blank, a safe reset script, and a README that covers the basics.
- **Usability:** open a file, read the comments, write the code, run it. Reset when it fades.

## Decisions
- The learner writes the code. Lesson files hold comments only, plus the least code needed to compile.
- Every exercise shows the Python equivalent, so Python stays fresh.
- Lesson 1 is checked by running it. Lesson 2 has one test file per step.
- Reset moves the old code to `attempts/`, never deletes it.
- No outside libraries. The random number generator is part of the lesson.
- Lesson 2 covers 1D and 2D `f64` arrays. Not included: broadcasting, other number types, threads.

## Acceptance criteria
- [x] Every lesson 1 file runs untouched.
- [x] Every lesson 2 test file fails on the blank lesson and passes against a throwaway solution.
- [x] `./reset.sh <topic>` resets only after `yes`; any other answer changes nothing.
- [x] An unknown topic gives an error and the list of topics.
- [x] Every exercise file has a Python equivalent.
- [x] README covers setup, compiling, running, testing, resetting and Jupyter.

## Sections
1. Reset script and its test
2. Lesson 1
3. Lesson 2: tests, then comment files
4. README, templates, checks

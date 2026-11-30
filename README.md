<p align="center">
<picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/alessioparolini2011/pxray/039b8209651f4d0d0dc9607201c132a98817f93e/assets/pxray-white.svg">
    <img align="center" alt="pxray logo" src="https://raw.githubusercontent.com/alessioparolini2011/pxray/039b8209651f4d0d0dc9607201c132a98817f93e/assets/pxray-black.svg" width="300">
</picture>
</p>

<p align="center">
    <img alt="Rust Edition 2024" src="https://shields.io/badge/Rust-2024-B7410E?style=for-the-badge&logo=rust&logoColor=white">
    <img alt="Beta Status" src="https://shields.io/badge/Status-Pre--release-blue?style=for-the-badge">
    <img alt="Clap" src="https://shields.io/badge/Clap-4.6.10-green?style=for-the-badge">
</p>

<p align="center">
  A lightning-fast CLI tool built in <strong>Rust</strong> to map Python projects, using instruments as trees or imports map to visualize and understand your codebase better!
</p>

> **The story behind the name:** **pxray** merges **X-Ray**—representing a tool that pierces beneath the surface to deeply inspect a codebase—with **P** for *project*. At the same time, the **P** at the front and the **y** at the end of X-ra**y** subtly spell **Py**, sealing its native Python DNA.

## The spark behind the project

Every useful tool usually starts with a personal annoyance. For me, it was the daily friction of
navigating medium-to-large Python codebases.

When working with Python, standard utilities like `ls` or general-purpose tree viewers like
[eza](https://github.com/eza-community/eza) are incredible at what they do, but they weren't built with
Python in mind. I kept running into the same issues: my view constantly cluttered by `.venv/` and `__pycache__`, and zero visibility into what actually matters inside the files—like import structures, `__all__` definitions, classes, or functions—without opening them one by one.

I wanted something lightweight and instant that could cut through the noise and answer a simple question:
*What does this codebase actually look under the hood?* That's why I started building **pxray**.

## Why Rust?

Good question. I chose **[Rust](https://www.rust-lang.org/)** not just because of its insane performance, but because I wanted
real engineering challenge. Stepping into systems programming forced me to rethink how memory, ownership,
and safety work at a lower level.

Wrestling with borrow checkers and performance constraints was tough, but it taught me how to build software that is both rock-solid and blazingly fast. For a tool meant to scan and parse directories in milliseconds, Rust was the only logical choice.

## How *pxray* stands out

**pxray** is built to sit right at the intersection of systems performance and Python-native design.

Right out of the box, it functions as a rock-solid, high-performance directory tree generator. Written in
Rust, it handles file system edge cases and potential errors cleanly without crashing. But what makes it
unique is its specific focus on the Python ecosystem:

* **Smart defaults over boilerplate:** No one wants to type long, tedious exclusion commands just to
hide`.venv/` or the endless repetition of `__pycache__` folders. pxray is built to cut through that
environment noise automatically.
* **A clear path forward:** While it currently masters fast directory visualization, its ultimate goal is
to evolve into a full project report generator—mapping dependencies, file metadata, and internal
structures all in one place.

## Current status

**pxray** is currently in **Pre-release version**. It's actively evolving, and I'm building it feature by feature as I test it on my own daily projects.

If you find it useful, or if you share a passion for developer tools and systems programming, feel free to
leave a star or drop a suggestion. Feedback is always welcome!
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/pxray_black.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/pxray-white.svg">
    <img alt="pxray logo" src="assets/pxray-white.svg" width="300">
  </picture>
</p>

<p align="center">
  <img alt="Rust Edition 2024" src="https://shields.io/badge/Rust-2024-B7410E?style=for-the-badge&logo=rust&logoColor=white">
</p>

<p align="center">
  A lightning-fast CLI tool built in <strong>Rust</strong> to map Python codebases—transforming basic directory trees into rich insights with file metadata, import graphs, and structural hierarchies.
</p>

## The project

**pyxray** isn’t just another directory tree generator; it’s the result of a developer scratching their own itch. Written entirely in **[Rust](https://www.rust-lang.org/)**, it's my first CLI tool.

Every great tool starts with a problem, and for me, that problem was daily frustration. As someone who works primarily with Python (alongside foundational C++ practice at school), I constantly needed clean overviews of my projects. Yet, existing utilities like `ls` or [eza](https://github.com/eza-community/eza) felt either too noisy—cluttering my view with `.venv/` or `__pycache__`— and required long, clunky commands just to hide them. I wanted something quick and easy to set up, that didn't just show me file names, but an instant, deep map of the project: **file weights, last-modified timestamps, import maps, and internal class/function sub-structures**.

That clinical pain point sparked **pyxray**, turning into a dual-purpose milestone for my growth as an engineer:

1. **Learn new coding skills:** Stepping out of my comfort zone, I wanted to learn a compiled, memory-safe language that forces you to face real computer science constraints. Wrestling directly with Rust’s **ownership, borrowing, and pointers** completely changed how I think about memory and performance.
2. **Building a Python-aware lens:** Instead of a generic tree, I engineered a tool built specifically for Python developers — one that filters out environment noise and surfaces the actual architecture, dependencies, and metrics of the codebase in a single command.

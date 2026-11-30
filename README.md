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

When working with Python, a simple tree generator, however efficient it may be, **isn't enough**. I kept running into the same issues: my view constantly cluttered by `.venv/` or `__pycache__`, and no visibility on the real core engine--like imports, `__all__` definitions, classes, functions...
I wanted something lightweight and instant that could cut through the noise and answer a simple question:
*What does this codebase actually look under the hood?* That's why I started building **pxray: a tool capable of giving you an in-depth view of your project!**

## Why Rust?

Good question. I chose **[Rust](https://www.rust-lang.org/)** not just because of its insane performance, but because I wanted
real engineering challenge. Stepping into systems programming forced me to rethink how memory, ownership,
and safety work at a lower level.

Wrestling with borrow checkers and performance constraints was tough, but it taught me how to build software that is both rock-solid and blazingly fast. For a tool meant to scan and parse directories in milliseconds, Rust was the only logical choice.

## Current status

**pxray** is currently in **Pre-release version**. It's actively evolving, and I'm building it feature by feature as I test it on my own daily projects.

If you find it useful, or if you share a passion for developer tools and systems programming, feel free to
leave a star **★** or drop a suggestion. Feedback is always welcome!

---

## How to use it?

**<span style="color: #e3c240;">To install and use pxray, you need [Rust +1.85](https://rust-lang.org/tools/install/) installed on your machine</span>**

Then, run in your terminal:
```shell
cargo install pxray
```
You can check if everything it's ok with:
```shell
pxray --version
```
The base command to run the tool is:
```shell
xray  # without "p"! (I choose to act in this way to make it faster to type)
```
**You can also use the executable file, for now only works on Windows**

Run this command in PowerShell to automatically download `pxray` and add it to your `PATH`:

```powershell
irm https://raw.githubusercontent.com/alessioparolini2011/pxray/main/install.ps1 | iex
```

>[!NOTE]
>Windows SmartScreen: Because pxray is an unsigned open-source binary, Windows may display a "Windows protected your PC" popup on the first run. Click "More info" and then "Run anyway" to proceed.

[Here](#features) you can find **pxray** features and how to use them!

## Features

### <span style="color: #249124;">tree</span>

Generates an ASCII tree of the directory

**Usage**

```shell
xray --tree [PATH]  # default "."
# you can also use "-t"
```






<p align="center">
<picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/alessioparolini2011/pxray/16d619a023678b52540746d45c677ae2a554d9d8/assets/pxray-logoV2-white.svg">
    <img align="center" alt="pxray logo" src="https://raw.githubusercontent.com/alessioparolini2011/pxray/16d619a023678b52540746d45c677ae2a554d9d8/assets/pxray-logoV2-black.svg" width="300">
</picture>
</p>

<p align="center">
    <img alt="Rust Edition 2024" src="https://shields.io/badge/Rust-2024-B7410E?style=for-the-badge&logo=rust&logoColor=white">
    <img alt="Beta Status" src="https://shields.io/badge/Status-Pre--release-blue?style=for-the-badge">
    <img alt="Clap" src="https://shields.io/badge/Clap-4.6.10-green?style=for-the-badge">
</p>

<p align="center">
  A lightning-fast CLI tool built in <strong>Rust</strong> to map code projects, using instruments as trees or imports map to visualize and understand your codebase better!
</p>

>**The story behind the name:** **pxray** merges **"X-ray"**—representing a tool that pierces beneath the surface to deeply inspect a codebase—with **"p"** standing for **project**!

## The spark behind the project

Every useful tool usually starts with a personal annoyance. For me, it was the daily friction of
navigating medium-to-large Python codebases.

When working on code projects, a simple tree generator, however efficient it may be, **isn't enough**. I kept running into the same issues: my view constantly cluttered by `.venv/` or `__pycache__`, and no visibility on the real core engine--like imports, definitions, classes, functions...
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


## How to install it?

Here you can find the different ways you can choose to install **pxray**, sorted by OS.

>[!TIP]
>In each case, then run `pxray --help` to see if everything is correctly installed!

---

### Cross-platform

These are the solutions to install this tool that works **on every OS**.

**cargo**

To use this method, you must have [Rust+1.90](https://rust-lang.org/tools/install/) installed on your machine.
Type
```shell
cargo install pxray
```
---

### Windows

These are the solution to install this tool that works **on Windows**.

**Scoop** *(recommended)*

Using [Scoop](https://scoop.sh/), a CLI package manager, to avoid annoying SmartScreen messages.

To install Scoop, run (**on Windows PowerShell**):
```shell
Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser
Invoke-RestMethod -Uri https://get.scoop.sh | Invoke-Expression  # this commands are took from Scoop website (https://scoop.sh/)
```

Then, to install **pxray**:
```shell
scoop bucket add alessioparolini2011 https://github.com/alessioparolini2011/scoop-alepar_cs  
scoop install pxray
```

**PowerShell script**

Open your terminal (be sure is **PowerShell**) and then run:
```shell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/alessioparolini2011/pxray/releases/download/v0.5.1/pxray-installer.ps1 | iex"
```
>[!WARNING]
>Using this specific method (the PS script), Windows may display an alert screen, SmartScreen (this is because **I recommend the first method, using Scoop**). To run pxray anyway, click "More info" and then "Run anyway". Anyway, if you don't trust the code you can check the code here in the repo!

---

### macOS/Linux

These are the methods to install pxray on macOS and Linux

**Homebrew** *(recommended)*

Using [Homebrew](https://brew.sh/), a CLI package manager for macOS and Linux.

To install Homebrew, run **in the bash**:
```shell
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)" # this command is took from Homebrew website (https://brew.sh/)
```

Then, to install pxray:

```shell
brew install alessioparolini2011/tap/pxray
```

**Bash script**

You can also install pxray directly in the Bash, by entering:

```shell
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/alessioparolini2011/pxray/releases/download/v0.5.1/pxray-installer.sh | sh
```
>[!WARNING]
> Using this specific method (manual download/script), macOS may display a security alert from Gatekeeper (this is why **I recommend the first method, using Homebrew**). To run pxray anyway, go to **System Settings > Privacy & Security**, scroll down, and click **"Open Anyway"**. Anyway, if you don't trust the code, you can check it directly here in the repo!

## How to use it?

You can check if everything is ok with:
```shell
pxray --version
```
And try:
```shell
pxray --help
```

## Features

### <span style="color: #249124;">tree</span>

Generates an ASCII tree of the directory like this: <br>
<img src="./assets/tree-example.png" width="300" alt="pxray tree example" />

**Usage**

```shell
pxray --tree [PATH]  # default "."
# you can also use "-t"
```

You can use the flag `--no-symbols` (or the short version `-S`) to remove the symbols printing from the tree (**you will not see the classes or function or other code resources**):

```shell
pxray --tree [PATH] --no-symbols
```

Use `--no-colors` (or `-C`) to disable colors in the output:

```shell
pxray --tree [PATH] --no-colors
```

By default, the tree shows only the names of code symbols. Use `--whole-sign` (or `-W`) to show each symbol's full declaration instead:

```shell
pxray --tree [PATH] --whole-sign
```

For declarations with a body, the body itself is not included. You can combine these flags as needed:

```shell
pxray --tree [PATH] --no-colors --whole-sign
```


# Git Clone

A simple Git clone that implements basic commands.

## Installation

Make sure that Rust is installed, and then install the binary after cloning the
repo:

```bash
git clone https://github.com/emirhan8180/git-clone.git
cd git-clone
cargo install --path .
```

## Usage

It implements very basic versions of these Git commands with very little differences:
`init`, `hash-object`, `cat-file`, `write-tree`, `commit-tree`

You can call them with `git-clone <command>` and for help you can use
`git-clone help <command>`.

`write-tree` and `commit-tree` don't include some information in the object and
they don't need a staging area set up for the sake of simplicity.

# I x y

Simple command line application to track time

# Configuration

The time log will be stored at `IXY_LOG`. If the variable is not set, it will be stored at `$HOME/time_sheet.json`


# Installation

Install from git with cargo `cargo install --git https://github.com/glaserL/ixy`
## Adding shell completion

You can run `i --generate <SHELL>` to generate auto completions. E.g. for `zsh`, put the following in `~/.zshrc`:

`eval "$(i --generate zsh)"`

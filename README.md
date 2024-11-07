![Release Status](https://github.com/glaserL/ixy/actions/workflows/release.yml/badge.svg)

---

# I x Y

A simple and fast CLI to track time spent x'ing y.

![entry.tape](https://github.com/glaserL/ixy/blob/main/assets/entry.gif)
## Usage

```
Usage: ixy [OPTIONS]
       ixy <COMMAND>

Commands:
  status     Shows current activity
  log        Shows the log of activity
  do         Start recording an acitivity
  end        End the current activity and save it
  abort      End the current activity without recording
  did        Record an acitivity from the past
  summarize  Summarize activities on a day by duration
  help       Print this message or the help of the given subcommand(s)

Options:
      --generate <SHELL>  Generates the completion code for the provided shell [possible values: bash, elvish, fish, powershell, zsh]
  -h, --help              Print help
  -V, --version           Print version
```

## Reporting

Its hard to remember to take out the trash. It's even harder to remember how much time you spent on something last week.

Use `I summarize` to help you remember.

![I summarize](assets/reporting.gif)

# Installation

Install from git with cargo `cargo install --git https://github.com/glaserL/ixy`

## Adding shell completion

You can run `i --generate <SHELL>` to generate auto completions. E.g. for `zsh`, put the following in `~/.zshrc`:

`eval "$(i --generate zsh)"`

# Configuration

The time log will be stored at `IXY_LOG`. If the variable is not set, it will be stored at `$HOME/time_sheet.json`

# Development

## Build demo gifs

Simply run `zsh scripts/build_demo_gifs.sh`, which will build each `.tape` file in the `vhs` directory and put them in `assets`.







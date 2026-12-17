# prework-cli

Test your Vets Who Code prework from your own terminal.

`vwc` checks your setup, verifies each module, and confirms your site is live. You get answers in seconds, with a fix for anything that fails. When everything passes, it gives you the code that unlocks your application.

You don't need to know Rust or anything about how this tool is built. If you can open a terminal, you can use it.

## Who this is for

Veterans and military spouses working through the [Vets Who Code Prework](https://github.com/Vets-Who-Code/Prework) on the way to the accelerator.

## Install

**macOS and Windows (WSL):**

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/Vets-Who-Code/prework-cli/releases/latest/download/prework-cli-installer.sh | sh
```

Confirm it worked:

```sh
vwc --version
```

On Windows, run this inside WSL. The [Windows tooling guide](https://github.com/Vets-Who-Code/Prework/tree/master/tooling-guides) walks you through WSL setup.

## Quick start

Run these in order as you move through the prework.

```sh
vwc doctor          # 1. Is my machine set up?
vwc check           # 2. Is my work correct so far?
vwc live <your-url> # 3. Is my site live?
vwc submit          # 4. I'm done. Get my application code.
```

## Commands

### `vwc doctor`

Checks that Git, VS Code, and your GitHub login are ready. Run it first. If something is missing, it tells you what and links you to the fix.

### `vwc check`

Tests your prework inside your own repo. Run it from your repo's folder.

```sh
vwc check      # every module
vwc check 3    # only Module 3
```

Sample output:

```
Module 3: Git & GitHub
  ✓ Repo is connected to GitHub
  ✓ Multiple commits found
  ✗ No merged pull request found
    Fix: open a pull request from a branch and merge it.
    Guide: https://github.com/Vets-Who-Code/Prework/tree/master/modules

2 of 3 passed
```

### `vwc live <url>`

Confirms your portfolio is deployed and matches your repo.

```sh
vwc live https://your-username.github.io/your-repo
```

### `vwc submit`

Runs every check one more time and sends your results to Vets Who Code. When you pass, you get a one-time application code. Enter that code at [vetswhocode.io/apply](https://vetswhocode.io/apply).

Your work gets rechecked on our side, so the code reflects what's in your GitHub repo and on your live site.

## A failed check is normal

Everyone fails checks on the way through. Each failure tells you what to fix and where to read about it. Fix it, run the check again, and keep moving. You can run `vwc check` as many times as you need.

## Using AI

The prework rules apply here too. Use AI to explain a concept, read an error, or quiz you. Write the code yourself. You'll be interviewed on everything you build, and the work you do now is what makes that interview easy.

## Troubleshooting

- **`vwc: command not found`**: close your terminal, open a new one, and try again. If it still fails, rerun the install command.
- **GitHub login fails in `vwc doctor`**: run `gh auth login` and follow the prompts.
- **`vwc live` fails on a new site**: GitHub Pages can take a few minutes after your first deploy. Wait, then run it again.
- **Still stuck?** [Open an issue](https://github.com/Vets-Who-Code/prework-cli/issues) and include the output of `vwc doctor`.

## Contributing

Alumni and mentors are welcome. See the [open issues](https://github.com/Vets-Who-Code/prework-cli/issues) for what's next. The project is a Cargo workspace with three crates: `checks`, `cli`, and `server`.

## About Vets Who Code

Vets Who Code is a veteran-led 501(c)(3) software engineering accelerator. Learn more at [vetswhocode.io](https://vetswhocode.io).

# 21. Publishing

## The game

```console
cargo build --release
```

`target\release\siltborne.exe` is all you need; there are no image or audio files. Tell your players four things:

- Run it in Windows Terminal.
- The window needs at least 80x24, and 120x35 or more is better.
- Turn off a Japanese or other input method (IME).
- `Ctrl` + `-` makes the text smaller and the view wider.

Windows may show a warning the first time an unsigned executable is started.

## Before you publish

- Are the names, art, text, and music yours, or are you allowed to use them?
- Check the licenses of the crates you use (Clione is MIT or Apache-2.0).
- Does `cargo test --release` pass?

## This book

It is made with [mdBook](https://rust-lang.github.io/mdBook/).

```text
book/
├ ja/  en/      text and configuration of each language
├ code/         the code shown in the book
├ check.py      verifies that the steps work
docs/           the built site, which is what you publish
├ index.html    language selection
└ ja/  en/
```

```console
cargo install mdbook
mdbook build book/ja
mdbook build book/en
```

To publish it on GitHub Pages:

1. Commit everything including `docs/` and push it to GitHub.
2. Open **Settings → Pages** of the repository.
3. Set the source to **Deploy from a branch**, the branch to `main`, and the folder to `/docs`, then save.

`docs/.nojekyll` is an empty file that keeps GitHub from processing the site. Do not delete it.

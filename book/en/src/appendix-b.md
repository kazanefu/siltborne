# Appendix B. Troubleshooting

## Building

**`cargo clean` stops with "Access is denied"**
The rust-analyzer of your editor has loaded DLLs from `target\debug`. Stop the language server or close the editor, then try again.

**`linker 'link.exe' not found`**
The Visual Studio C++ build tools are missing. See chapter 3.

**There are errors although everything was pasted**
Check the order, and the listings marked "add directly (no blank line)". `sim.rs` does not compile before the end of chapter 14. If that does not help, compare your files with `src/` in the repository.

**`system parameters have conflicting access to the same type`**
A system requests the same type twice. See chapter 4.

## Screen and input

**It is very slow**
Use `cargo run --release` and make the window smaller.

**Keys do nothing**
Turn off the input method (IME).

**Columns are misaligned**
Use Windows Terminal. If you draw double-width characters yourself, the cell to the right needs `Cell::WIDE_TAIL`.

**The mouse does nothing**
Check that `InputSettings::game()` is inserted. Mouse capture is off by default.

**The terminal looks wrong after the program was killed**
Open a new tab. After an ordinary exit or a panic, the engine restores it.

## Sound

**There is no sound**
Toggle it with `N`. If no audio device can be opened, the engine continues silently.

## The world

**Matter never rests, and it is slow**
Look for reactions that keep changing each other. Adding your new material to the test in chapter 6 that checks that a settled world sleeps will find it.

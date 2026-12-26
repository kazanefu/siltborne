"""Follows the book like a reader and verifies the result.

Every chapter marks its code blocks with HTML comments (invisible on the page):

    <!-- file: src/mat.rs new -->     the next block starts (or replaces) the file
    <!-- file: src/mat.rs add -->     the next block is appended after a blank line
    <!-- file: src/mat.rs cont -->    the same without a blank line
    <!-- mod: gun -->                 `mod gun;` is added to src/main.rs
    <!-- run: cargo test -->          the project must pass this command at this point

Usage: python book/check.py [--no-run] [ja|en ...]
"""
import os, pathlib, re, subprocess, sys

BOOK = pathlib.Path(__file__).resolve().parent
ROOT = BOOK.parent
MARK = re.compile(r"<!-- (file|mod|run): (.+?) -->")


def include(page, spec):
    path, _, anchor = spec.partition(".rs:")
    file = (page.parent / (path + ".rs" if anchor else spec)).resolve()
    text = file.read_text(encoding="utf8")
    if anchor:
        text = text.split(f"// ANCHOR: {anchor}\n")[1].split(f"// ANCHOR_END: {anchor}\n")[0]
    return "".join(l for l in text.splitlines(True) if "// ANCHOR" not in l)


def block_after(page, text, at):
    body = re.compile(r"^```[^\n]*\n(.*?)^```", re.S | re.M).search(text, at).group(1)
    return re.sub(r"\{\{#include (.+?)\}\}\n", lambda m: include(page, m[1]), body)


def check(lang, run):
    out = ROOT / "target" / "book-check" / lang
    (out / "src").mkdir(parents=True, exist_ok=True)
    files, blocks = {}, 0
    env = dict(os.environ, CARGO_TARGET_DIR=str(ROOT / "target" / "book-check" / "target"))
    src = BOOK / lang / "src"
    for name in re.findall(r"\]\((.+?\.md)\)", (src / "SUMMARY.md").read_text(encoding="utf8")):
        page = src / name
        text = page.read_text(encoding="utf8")
        for m in MARK.finditer(text):
            kind, arg = m.groups()
            if kind == "file":
                path, how = arg.split()
                code = block_after(page, text, m.end())
                files[path] = code if how == "new" else files[path] + ("\n" if how == "add" else "") + code
                blocks += 1
            elif kind == "mod":
                main = files["src/main.rs"]
                last = [x.end() for x in re.finditer(r"^mod \w+;\n", main, re.M)][-1]
                files["src/main.rs"] = main[:last] + f"mod {arg};\n" + main[last:]
            else:
                for path, code in files.items():
                    target = out / path
                    target.parent.mkdir(parents=True, exist_ok=True)
                    if not target.exists() or target.read_text(encoding="utf8") != code:
                        target.write_text(code, encoding="utf8", newline="\n")
                if run:
                    r = subprocess.run(arg.split(), cwd=out, env=env, capture_output=True, text=True, encoding="utf8")
                    results = re.findall(r"test result: .*?failed", r.stdout)
                    print(f"  {name}: {arg}: {'ok' if r.returncode == 0 else 'FAILED'} {' '.join(results)}", flush=True)
                    if r.returncode:
                        sys.exit(r.stdout[-3000:] + r.stderr[-6000:])
    expected = {f"src/{p.name}": p for p in (ROOT / "src").glob("*.rs")} | {"Cargo.toml": ROOT / "Cargo.toml"}
    wrong = [n for n, p in expected.items() if files.get(n) != p.read_text(encoding="utf8")]
    if wrong:
        sys.exit(f"{lang}: differs from the game: {', '.join(wrong)}")
    print(f"{lang}: {blocks} code blocks reproduce all {len(expected)} files of the game exactly")


args = sys.argv[1:]
for lang in [a for a in args if a in ("ja", "en")] or ["ja", "en"]:
    check(lang, "--no-run" not in args)

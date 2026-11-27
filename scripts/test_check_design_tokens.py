#!/usr/bin/env python3
"""Tests for scripts/check_design_tokens.py (ADR 0026, section 4).

Run: python3 scripts/test_check_design_tokens.py
"""
import subprocess
import sys
import tempfile
from pathlib import Path

CHECKER = Path(__file__).resolve().parent / "check_design_tokens.py"

failures = []


def check(name: str, condition: bool, detail: str = ""):
    if condition:
        print(f"  OK   {name}")
    else:
        print(f"  FAIL {name}  {detail}")
        failures.append(name)


def scan(files: dict) -> tuple:
    """Runs the checker on a tree holding only `files`, and returns (exit code, output)."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "web" / "src").mkdir(parents=True)
        for rel, content in files.items():
            path = root / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8")
        run = subprocess.run(
            [sys.executable, str(CHECKER), str(root)], capture_output=True, text=True
        )
        return run.returncode, run.stdout + run.stderr


def css(*declarations: str) -> str:
    return ".probe {\n" + "".join(f"  {d};\n" for d in declarations) + "}\n"


def reported(out: str, where: str, text: str) -> bool:
    """`where` is a path, or a path and line as `path:line:`."""
    prefix = where if where.endswith(":") else where + ":"
    return any(line.startswith(prefix) and text in line for line in out.splitlines())


def test_hex_colours():
    forms = ["#abc", "#abcd", "#a1b2c3", "#a1b2c3d4"]
    rc, out = scan({"web/src/x.css": css(*(f"color: {h}" for h in forms))})
    missed = [h for h in forms if not reported(out, "web/src/x.css", h)]
    check("a hex colour is reported", rc == 1 and not missed, f"rc={rc} missed={missed}\n{out}")


def test_colour_functions():
    functions = ["rgb", "rgba", "hsl", "hsla", "hwb", "lab", "lch", "oklab", "oklch", "color"]
    missed = []
    for fn in functions:
        rc, out = scan({"web/src/x.css": css(f"background: {fn}(0 0 0)")})
        if rc != 1 or not reported(out, "web/src/x.css", f"{fn}("):
            missed.append(fn)
    check("a colour function is reported", not missed, f"missed={missed}")


def test_named_colours():
    named = ["color: red", "background: white", "border-color: navy", "outline-color: teal"]
    missed = []
    for decl in named:
        rc, out = scan({"web/src/x.css": css(decl)})
        if rc != 1 or not reported(out, "web/src/x.css", decl):
            missed.append(decl)
    keywords = [
        "color: transparent",
        "color: currentColor",
        "color: inherit",
        "background: initial",
        "border-color: unset",
        "grid-area: red",
    ]
    rc, out = scan({"web/src/x.css": css(*keywords)})
    check(
        "a named colour is reported but keywords are not",
        not missed and rc == 0,
        f"missed={missed} keywords rc={rc}\n{out}",
    )


def test_literal_lengths():
    units = ["px", "rem", "em", "ex", "ch", "pt", "pc", "cm", "mm", "in", "q"]
    missed = []
    for unit in units:
        rc, out = scan({"web/src/x.css": css(f"margin-top: 3{unit}")})
        if rc != 1 or not reported(out, "web/src/x.css", f"3{unit}"):
            missed.append(unit)
    rc, out = scan({"web/src/x.css": css("padding: 0 1.5rem", "padding-left: 13px")})
    shorthand_and_longhand = (
        rc == 1
        and reported(out, "web/src/x.css:2:", "1.5rem")
        and reported(out, "web/src/x.css:3:", "13px")
    )
    rc_ok, out_ok = scan(
        {"web/src/x.css": css("margin: 0", "padding: 0px", "width: 50%", "gap: var(--space-4)")}
    )
    check(
        "a literal length is reported but zero and tokens are not",
        not missed and shorthand_and_longhand and rc_ok == 0,
        f"missed={missed}\n{out}\n{out_ok}",
    )


def test_font_declarations():
    literal = [
        "font-family: Georgia, serif",
        "font-size: large",
        "line-height: 1.5",
        "letter-spacing: normal",
        "font: bold small-caps",
    ]
    missed = []
    for decl in literal:
        rc, out = scan({"web/src/x.css": css(decl)})
        if rc != 1 or not reported(out, "web/src/x.css", decl):
            missed.append(decl)
    rc, out = scan({"web/src/x.css": css("font: inherit", "font-family: var(--font-sans)")})
    check(
        "a literal font declaration is reported",
        not missed and rc == 0,
        f"missed={missed} tokens rc={rc}\n{out}",
    )


def test_inline_style_attributes():
    attributes = {
        "static": '<p style="color: var(--ink)">x</p>',
        "bound": "<p :style=\"{ color: 'var(--ink)' }\">x</p>",
        "v-bind": "<p v-bind:style=\"{ color: 'var(--ink)' }\">x</p>",
    }
    missed = []
    for kind, markup in attributes.items():
        rc, out = scan({"web/src/components/A.vue": f"<template>\n  {markup}\n</template>\n"})
        if rc != 1 or not reported(out, "web/src/components/A.vue:2:", "style"):
            missed.append(kind)
    rc, out = scan({"web/index.html": f"<html><body>{attributes['static']}</body></html>\n"})
    if rc != 1 or not reported(out, "web/index.html", "style"):
        missed.append("index.html")
    rc, out = scan(
        {"web/src/components/A.vue": '<template>\n  <p class="body">x</p>\n</template>\n<style>\n.a { color: var(--ink); }\n</style>\n'}
    )
    check(
        "an inline style attribute is reported",
        not missed and rc == 0,
        f"missed={missed} clean component rc={rc}\n{out}",
    )


def test_only_the_design_directory_is_exempt():
    literal = css("padding: 13px")
    rc_exempt, out_exempt = scan(
        {"web/src/design/bundle.css": literal, "web/src/x.test.ts": "const c = '#ffffff; 13px'\n"}
    )
    rc, out = scan(
        {"web/src/designs/x.css": literal, "web/src/components/design.css": literal}
    )
    check(
        "only the design directory is exempt",
        rc_exempt == 0
        and "0 files scanned" in out_exempt
        and rc == 1
        and reported(out, "web/src/designs/x.css", "13px")
        and reported(out, "web/src/components/design.css", "13px"),
        f"\n{out_exempt}\n{out}",
    )


def test_vue_style_block_literals():
    component = (
        "<template>\n  <p>x</p>\n</template>\n<style scoped>\n.a {\n"
        "  font-family: Georgia, serif;\n  color: navy;\n}\n</style>\n"
    )
    rc, out = scan({"web/src/components/A.vue": component})
    check(
        "a literal in a .vue style block is reported",
        rc == 1
        and reported(out, "web/src/components/A.vue:6:", "font-family: Georgia, serif")
        and reported(out, "web/src/components/A.vue:7:", "named colour 'navy'"),
        f"rc={rc}\n{out}",
    )


def test_svg_colour_attributes():
    planted = {
        "fill": '<path fill="black" />',
        "stroke": "<path stroke='red' />",
        "color": '<g color="navy" />',
        "stop-color": '<stop stop-color="white" />',
        "flood-color": '<feFlood flood-color="teal" />',
        "lighting-color": '<feDiffuseLighting lighting-color="gold" />',
        "bound": "<circle :stroke=\"'red'\" />",
        "v-bind": "<circle v-bind:fill=\"danger ? 'maroon' : 'currentColor'\" />",
    }
    missed = []
    for kind, svg in planted.items():
        rc, out = scan({"web/src/components/A.vue": f"<template>\n  <svg>{svg}</svg>\n</template>\n"})
        if rc != 1 or not reported(out, "web/src/components/A.vue:2:", "named colour"):
            missed.append(kind)
    clean = (
        '<template>\n  <svg><path fill="currentColor" stroke="none" />'
        '<circle :fill="tan ? \'currentColor\' : \'none\'" data-color="red" /></svg>\n</template>\n'
    )
    rc, out = scan({"web/src/components/A.vue": clean})
    check(
        "a named colour in an SVG colour attribute is reported",
        not missed and rc == 0,
        f"missed={missed} clean rc={rc}\n{out}",
    )


def test_script_style_and_colour_writes():
    def component(body: str) -> str:
        return (
            "<script setup lang=\"ts\">\nfunction paint(el: HTMLElement) {\n"
            f"  {body}\n}}\n</script>\n<template>\n  <p>x</p>\n</template>\n"
        )

    writes = [
        "el.style.color = 'var(--ink)'",
        "el.style['margin'] = '0'",
        "el.style.cssText = ''",
        "el.style.setProperty('margin', '0')",
        "el.setAttribute('style', '')",
        "el.setAttribute('fill', 'black')",
        'el.setAttribute("stop-color", "white")',
    ]
    missed = []
    for body in writes:
        rc, out = scan({"web/src/components/A.vue": component(body)})
        if rc != 1 or not reported(out, "web/src/components/A.vue:3:", ""):
            missed.append(body)
    rc, out = scan({"web/src/components/A.vue": component("el.setAttribute('fill', 'black')")})
    names_colour = reported(out, "web/src/components/A.vue:3:", "black")
    harmless = [
        "const id = '#abc'; const style = 'compact'; el.classList.add('et-btn', id, style)",
        "if (el.style.color === '') el.setAttribute('fill', 'currentColor')",
        "el.setAttribute('aria-label', 'red')",
    ]
    rc_clean, out_clean = scan({"web/src/components/A.vue": component("\n  ".join(harmless))})
    check(
        "a script that writes a style or a colour is reported",
        not missed and names_colour and rc_clean == 0,
        f"missed={missed}\n{out}\nclean rc={rc_clean}\n{out_clean}",
    )


def test_scripts_and_comments_are_not_styling():
    rc, out = scan(
        {
            "web/src/x.css": "/* was padding: 13px and #fff */\n.a { padding: var(--space-1); }\n",
            "web/src/components/A.vue": "<script setup lang=\"ts\">\nconst id = '#abc'\n</script>\n<template>\n  <!-- 13px -->\n  <p>x</p>\n</template>\n",
        }
    )
    check("a comment or a script block is not styling", rc == 0, out)


if __name__ == "__main__":
    print("Design tokens (ADR 0026)")
    test_hex_colours()
    test_colour_functions()
    test_named_colours()
    test_literal_lengths()
    test_font_declarations()
    test_inline_style_attributes()
    test_only_the_design_directory_is_exempt()
    test_vue_style_block_literals()
    test_svg_colour_attributes()
    test_script_style_and_colour_writes()
    test_scripts_and_comments_are_not_styling()

    print()
    if failures:
        print(f"{len(failures)} failures: {', '.join(failures)}")
        sys.exit(1)
    print("all green")

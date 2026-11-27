#!/usr/bin/env python3
"""Fails on any styling value outside the design system's tokens (ADR 0026, section 4).

Scans web/index.html and every .vue and .css file under web/src, except
web/src/design/, the verbatim copy of the pinned design system. In markup,
<script> blocks are read only for writes to an element's style or colour
attributes; .ts modules and v-bind() in <style> blocks are not scanned.

Run: python3 scripts/check_design_tokens.py [ROOT]
"""
import re
import sys
from pathlib import Path

EXEMPT_DIR = "web/src/design"

HEX = re.compile(r"#(?:[0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{3,4})(?![\w-])")

COLOUR_FUNCTION = re.compile(
    r"(?<![\w-])(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\s*\(", re.IGNORECASE
)

LENGTH = re.compile(
    r"(?<![\w.#-])[-+]?(\d+\.?\d*|\.\d+)(px|rem|em|ex|ch|pt|pc|cm|mm|in|q)(?![\w-])",
    re.IGNORECASE,
)

DECLARATION = re.compile(r"(?<![\w-])([a-zA-Z-]+)\s*:\s*([^;{}]*)")

STYLE_ATTRIBUTE = re.compile(r"(?<=[\s<])(?:v-bind:|:)?style\s*=", re.IGNORECASE)

COLOUR_ATTRIBUTES = ("fill", "stroke", "color", "stop-color", "flood-color", "lighting-color")
COLOUR_ATTRIBUTE = re.compile(
    r"(?<=[\s<])(v-bind:|:)?(" + "|".join(COLOUR_ATTRIBUTES) + r")\s*=\s*(\"[^\"]*\"|'[^']*')",
    re.IGNORECASE,
)

STYLE_WRITE = re.compile(
    r"\.style(?:\.[A-Za-z_$][\w$]*|\s*\[[^\]]*\])?\s*\+?=(?!=)|\.style\.setProperty\s*\("
)
SET_ATTRIBUTE = re.compile(r"\.setAttribute\s*\(\s*(['\"`])([\w:-]+)\1\s*,([^)\n]*)")
STRING_LITERAL = re.compile(r"'[^'\n]*'|\"[^\"\n]*\"|`[^`]*`")

FONT_PROPERTIES = {"font", "font-family", "font-size", "line-height", "letter-spacing"}
TOKEN_OR_INHERIT = re.compile(r"^(?:var\(--[\w-]+\)|inherit)(?:\s*!important)?$")

COLOUR_PROPERTIES = {
    "color",
    "fill",
    "stroke",
    "box-shadow",
    "text-shadow",
    "caret-color",
    "accent-color",
}
COLOUR_PROPERTY_PREFIXES = ("background", "border", "outline", "text-decoration", "column-rule")

NAMED_COLOURS = set(
    """
    aliceblue antiquewhite aqua aquamarine azure beige bisque black blanchedalmond
    blue blueviolet brown burlywood cadetblue chartreuse chocolate coral
    cornflowerblue cornsilk crimson cyan darkblue darkcyan darkgoldenrod darkgray
    darkgreen darkgrey darkkhaki darkmagenta darkolivegreen darkorange darkorchid
    darkred darksalmon darkseagreen darkslateblue darkslategray darkslategrey
    darkturquoise darkviolet deeppink deepskyblue dimgray dimgrey dodgerblue
    firebrick floralwhite forestgreen fuchsia gainsboro ghostwhite gold goldenrod
    gray green greenyellow grey honeydew hotpink indianred indigo ivory khaki
    lavender lavenderblush lawngreen lemonchiffon lightblue lightcoral lightcyan
    lightgoldenrodyellow lightgray lightgreen lightgrey lightpink lightsalmon
    lightseagreen lightskyblue lightslategray lightslategrey lightsteelblue
    lightyellow lime limegreen linen magenta maroon mediumaquamarine mediumblue
    mediumorchid mediumpurple mediumseagreen mediumslateblue mediumspringgreen
    mediumturquoise mediumvioletred midnightblue mintcream mistyrose moccasin
    navajowhite navy oldlace olive olivedrab orange orangered orchid palegoldenrod
    palegreen paleturquoise palevioletred papayawhip peachpuff peru pink plum
    powderblue purple rebeccapurple red rosybrown royalblue saddlebrown salmon
    sandybrown seagreen seashell sienna silver skyblue slateblue slategray
    slategrey snow springgreen steelblue tan teal thistle tomato turquoise violet
    wheat white whitesmoke yellow yellowgreen
    """.split()
)

CSS_COMMENT = re.compile(r"/\*.*?\*/", re.DOTALL)
HTML_COMMENT = re.compile(r"<!--.*?-->", re.DOTALL)
SCRIPT_BLOCK = re.compile(r"(<script\b[^>]*>)(.*?)(</script\s*>)", re.DOTALL | re.IGNORECASE)
STYLE_BLOCK = re.compile(r"<style\b[^>]*>(.*?)</style\s*>", re.DOTALL | re.IGNORECASE)
VAR_REFERENCE = re.compile(r"var\(\s*--[\w-]+")


def blank(text: str) -> str:
    """Keeps the newlines of what is removed, so line numbers stay true."""
    return re.sub(r"[^\n]", " ", text)


def named_colours(value: str) -> list:
    words = re.findall(r"(?<![\w-])[a-zA-Z]+(?![\w-])", VAR_REFERENCE.sub("", value))
    return [word for word in words if word.lower() in NAMED_COLOURS]


def string_literals(expression: str) -> str:
    """Only the quoted parts of a script expression: an identifier is not a colour."""
    return " ".join(m.group(0)[1:-1] for m in STRING_LITERAL.finditer(expression))


def is_colour_property(prop: str) -> bool:
    return (
        prop in COLOUR_PROPERTIES
        or prop.endswith("-color")
        or prop.startswith(COLOUR_PROPERTY_PREFIXES)
    )


def line_of(text: str, offset: int) -> int:
    return text.count("\n", 0, offset) + 1


def css_regions(text: str, markup: bool) -> list:
    """(start, end) offsets of the text holding CSS declarations."""
    if not markup:
        return [(0, len(text))]
    return [m.span(1) for m in STYLE_BLOCK.finditer(text)]


def violations(text: str, markup: bool) -> list:
    text = CSS_COMMENT.sub(lambda m: blank(m.group(0)), text)
    found = []

    def report(offset: int, offending: str, reason: str):
        found.append((line_of(text, offset), offending.strip(), reason))

    if markup:
        text = HTML_COMMENT.sub(lambda m: blank(m.group(0)), text)
        for block in SCRIPT_BLOCK.finditer(text):
            start, end = block.span(2)
            for m in STYLE_WRITE.finditer(text, start, end):
                report(m.start(), m.group(0), "script writes an inline style")
            for m in SET_ATTRIBUTE.finditer(text, start, end):
                name = m.group(2).lower()
                if name == "style":
                    report(m.start(), m.group(0), "script writes an inline style")
                elif name in COLOUR_ATTRIBUTES:
                    for word in named_colours(string_literals(m.group(3))):
                        report(m.start(), m.group(0), f"named colour '{word}'")
        text = SCRIPT_BLOCK.sub(lambda m: m.group(1) + blank(m.group(2)) + m.group(3), text)

    for m in HEX.finditer(text):
        report(m.start(), m.group(0), "hex colour")
    for m in COLOUR_FUNCTION.finditer(text):
        report(m.start(), m.group(0) + "...)", "colour function")
    for m in LENGTH.finditer(text):
        if float(m.group(1)) != 0:
            report(m.start(), m.group(0), "literal length")

    if markup:
        for m in STYLE_ATTRIBUTE.finditer(text):
            end = text.find(">", m.end())
            report(m.start(), text[m.start() : end if end != -1 else m.end()], "inline style")
        for m in COLOUR_ATTRIBUTE.finditer(text):
            value = m.group(3)[1:-1]
            if m.group(1):
                value = string_literals(value)
            for word in named_colours(value):
                report(m.start(), m.group(0), f"named colour '{word}'")

    for start, end in css_regions(text, markup):
        for m in DECLARATION.finditer(text, start, end):
            prop, value = m.group(1).lower(), m.group(2).strip()
            offset = m.start()
            if prop in FONT_PROPERTIES and not TOKEN_OR_INHERIT.match(value):
                report(offset, f"{prop}: {value}", "font declaration not a token")
            if is_colour_property(prop):
                for word in named_colours(value):
                    report(offset, f"{prop}: {value}", f"named colour '{word}'")

    return sorted(found)


def scanned_files(root: Path) -> list:
    files = []
    index = root / "web" / "index.html"
    if index.is_file():
        files.append(index)
    src = root / "web" / "src"
    exempt = root / EXEMPT_DIR
    for path in sorted(src.rglob("*")):
        if not path.is_file() or path.suffix not in {".vue", ".css"}:
            continue
        if exempt in path.parents:
            continue
        files.append(path)
    return files


def main(argv: list) -> int:
    root = Path(argv[1]).resolve() if len(argv) > 1 else Path(__file__).resolve().parent.parent
    files = scanned_files(root)
    failed = 0
    for path in files:
        rel = path.relative_to(root).as_posix()
        for line, offending, reason in violations(
            path.read_text(encoding="utf-8"), markup=path.suffix != ".css"
        ):
            print(f"{rel}:{line}: {offending}  ({reason})")
            failed += 1
    if failed:
        print(f"\n{failed} styling values are not design tokens (ADR 0026, section 4)")
        return 1
    print(f"no styling value outside the design tokens OK ({len(files)} files scanned)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

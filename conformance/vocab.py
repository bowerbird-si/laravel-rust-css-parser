import random
r = random.Random(0)

sel_atoms = ["a", "p", "div", "ul", ".cls", ".a", "#id", "*", ":hover", "::before", ":not(.x)", "[href]", '[href="y"]', "[data-x='1']", ":nth-child(2n+1)", "> ", "+ ", "~", " ", ",", "input[type=text]", "a:visited", ".b\\:c", ":is(a, b)", "|", "^=", "$=", "~=(", "é", "\\41 ", ".a b", "li:first-child", "tr > td", "[a=\"(\"]", "[a=']']", 'x[href="/*"]', "::-webkit-foo", ":root", ":lang(en)", "from", "50%", "100.5%", "0", "to,", "1,2"]
values = ["red", "1px", "-.5em", "1.2.3", "#fff", "#abcd", "#12345g", "#-1-1-1", "#abé", "#zzzzzzzz", "#", "rgb(1,2,3)", "rgb(1 2 3 / 50%)", "rgba(1,2,3,.5)", "hsl(1,2%,3%)", "hsla(var(--x))", "rgb(1,2,none)", "rgb(1px 2% 3)", "hsl(1)", "rgb(", "rgb()", "url(example.com/a.png)", 'url("x")', "url( 'y' )", "url(", "\"str\"", "'str'", "\"unterminated", "content:\\\"x\\\"", "calc(1px + 2em)", "calc( 1px + 2px )", "calc((1px + 2px)*2)", "calc(1px+2px)", "calc(1px - 2px)", "calc(", "progid:DXImageTransform.Microsoft.gradient(colorize=1)", "progid:x(a=1,b=2)", "[a b]", "[]", "[ ", "[a", "U+0025-00FF", "U+4??", "U+", "U+1234567", "1e5", "1e999", "-1e999", "1e", "1e+", "1..2", ".", "..", "5", "0", "-0", "0.00001", "100000000000000", "1e14", "123456789012345678", "1E5px", "1px2", "1 px", "10%", "1mozmm", "1kHz", "1Hz", "1turn", "1fr", "1ch", "1dvh", "1rem", "1vh", "1vmin", "1s", "1ms", "1deg", "1grad", "1rad", "1pc", "1in", "1cm", "1mm", "1pt", "1PX", "1Em", "inherit", "!important", " ! important", "!IMPORTANT", "!important no", "important", "var(--x, 1px)", "var(", "none", "transparent", "/", "+", "-", "*", "=", "(", ")", "((()))", ",", ";", ":", "a/b", "a,b", "a b", "a  b", "\\\\", "\\n", "\\r\\n", "\\d800", "\\0 ", "\\ ", "\\é", "\\(", "é", "中", "\u00a0", "\u0085", "a\u00a0b", "a\u0085b", "x\u000by", "\x0c", "A", "z", "_x", "-x", "--x", "x-", "a\\ b", "\"a\nb\"", "\"a;\"", "\"a}\"", "10e5", ".5e-5", "-.5e+5", "1.0", "1.50", "0.1", "0.0001", "999999999999999999999", "1 2 3", "1,2,3", "1/2/3", "rgb(0,0,0)", "rgb(255 255 255 / 1)", "hwb(1 2% 3%)", "color(display-p3 1 2 3)", "lab(1 2 3)", "rgb(1, 2, 3,)", "rgb(1 2 / var(--a))", "rgb(var(--a), 2, 3)", "rgb(none, 2, 3)", "rgb(1,2,3,4)", "rgbx(1,2,3)", "hslx(1,2,3)", "rgba(1)", "#123456789", "#1234567", "#1234", "#123", "#12", "#1", "#éab", "#ééab", "#aa中", "#a中中a", "#aééé", "1url(x)", "url url(x)", "url  (x)", "URL(x)", "calc (1px)", "CALC(1px)", "calc(1px)calc(2px)", "foo(1;2)", "foo(}", "foo()", "foo(,", "foo(=)", "foo( )", "foo(a=b)", "foo(a,b)", "[a] [b]", "[a,b]", "[a\nb]", "[a,b", "[é]", "[中 b]", "U+0-10FFFF", "U+???", "U+10FFFF-10FFFF", "U+-", "U+1-2-3", "u+1"]
props = ["color", "background", "margin", "padding", "font", "font-family", "font-size", "src", "width", "content", "--custom", "--", "-webkit-flex", "grid-template-areas", "grid-template-columns", "transition", "x", "", "COLOR", "border", "unicode-range", "filter", "a", "transition-property", "background-image", "list-style"]
at_names = ["media", "import", "charset", "namespace", "keyframes", "-webkit-keyframes", "font-face", "page", "supports", "container", "layer", "scope", "starting-style", "document", "region-style", "font-feature-values", "unknown", "media-x", "x-media", "MOBILE", "charset-x", "keyframe", "-moz-keyframes", "i", "impor", "mediascreen", "layer-x", "-webkit-layer"]
at_args = ["", " screen", " screen and (min-width: 768px)", " url(example.com/x.css)", " url(example.com/x.css) screen", ' "utf-8"', ' "iso-8859-1"', ' url("https://example.com/ns")', ' svg url("https://example.com/svg")', ' svg', " name", " name{", " reset, base", " (foo {", " (foo)", " a(b)", " a)b", " a(b))", " (a)(b)", " foo;bar", " (min-width:1px) and (max-width:2px)", ' url("x") (', " x,y; ", ' url(example.com/a.css) print and (orientation:landscape)', ' "a;b"', " url(a) screen,", " reset", " 1", " 100%", " from", ' "utf-8" junk', ' url(x) }', " url(x) {", " url(x) ;", " url(x)no-space"]
comments = ["/* c */", "/**/", "/*", "*/", "/* a */ /* b */", "/*\n*/", "/* } */", "/* ; */", "/* * */", "/*! */", "/* /* */"]

def ws():
    return r.choice(["", " ", " ", "  ", "\n", "\t", "\r\n", "/* c */ ", " \n ", "\x0c", "\x0b", "\u00a0", "\u0085", ""])

def value_list():
    n = r.randint(1, 4)
    parts = []
    for i in range(n):
        parts.append(r.choice(values))
        if i < n - 1:
            parts.append(r.choice([" ", ",", "/", "  ", ", ", " / ", ""]))
    return "".join(parts)

def decl():
    p = r.choice(props) if r.random() < 0.85 else r.choice(values)
    v = value_list()
    tail = r.choice([";", ";", ";", "", " ;", ";;", " !important;", " !important", "; ;", " !important ;", "; !important"])
    return f"{ws()}{p}{ws()}:{ws()}{v}{ws()}{tail}"

def selector():
    n = r.randint(1, 4)
    s = "".join(r.choice(sel_atoms) for _ in range(n))
    if r.random() < 0.2:
        s = s.strip()
    return s if s else "a"

def block(depth=0):
    s = ws() + selector() + ws() + "{" + ws()
    for _ in range(r.randint(0, 3)):
        s += decl() + ws()
    close = r.choice(["}", "}", "}", "}", "", "}}", ";}"])
    if depth < 2 and r.random() < 0.12:
        s += at_rule(depth + 1) + ws()
    return s + close

def at_rule(depth=0):
    name = r.choice(at_names)
    arg = r.choice(at_args)
    s = ws() + "@" + ws() + name + arg + ws()
    if name in ("media", "supports", "container", "layer", "scope", "document", "region-style", "font-feature-values", "starting-style") and arg.strip() in ("", "reset, base", "reset", "1", "100%", "from", "x,y;") or r.random() < 0.35:
        body = ""
        for _ in range(r.randint(0, 2)):
            body += (block(depth + 1) if r.random() < 0.75 or depth >= 2 else at_rule(depth + 1)) + ws()
        s += "{" + body + r.choice(["}", "}", "}", ""])
    else:
        s += r.choice([";", ";", ";", "", " ;"])
    return s

def stylesheet():
    n = r.randint(1, 5)
    s = ""
    for _ in range(n):
        k = r.random()
        if k < 0.55:
            s += block() + ws()
        elif k < 0.85:
            s += at_rule() + ws()
        elif k < 0.95:
            s += r.choice(comments) + ws()
        else:
            s += r.choice(["}", "{", ";", ":", "@", ",", "}}}"]) + ws()
    return s

def corrupt(s):
    # insert / delete / replace a few characters to reach the recovery paths
    s = list(s)
    for _ in range(r.randint(1, 3)):
        if not s:
            break
        i = r.randrange(len(s))
        k = r.random()
        if k < 0.4:
            s.insert(i, r.choice(['{', '}', ';', ':', '(', ')', ',', '!', '/', '*', '"', "'", '\\', '[', ']', '#', '%', ' ', '\n', '/*', '*/', 'url(', 'rgb(', '@', 'é', '中', '\x0b', '\x00', '<', '>', '?', '&', '~', '=', '+', '-', '.', 'U+', 'calc(']))
        elif k < 0.75:
            del s[i]
        else:
            s.insert(i, s[r.randrange(len(s))])
    return "".join(s)


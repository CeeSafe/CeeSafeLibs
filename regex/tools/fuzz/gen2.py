import random, sys
random.seed(int(sys.argv[1]))
ATOMS = ["a", "b", "é", "É", "日", "σ", "Σ", "ς", "k", "K", "ſ", "s", "\\x{e9}", "\\u00C9", "\\.", "\\-", "[a-zé]", "[^bé]", "[à-ÿ]",
         "(?i:é)", "(?i:[a-c])", "(?i:σ)", "(?i:k)", "(?i:s)", "[[:upper:]]", "(?i:[[:upper:]])", "\\W", "\\S", "\\D", "[\\w\\s]",
         "[^\\W]", ".", "(?s:.)", "\\A", "\\z", "^", "$", "(?m:^)", "(?m:$)", "\\b", "\\B", "\\n", "[\\n]", "[\\]a]", "[a\\-]"]
QUANT = ["", "", "", "*", "+", "?", "*?", "+?", "??", "{2}", "{1,2}", "{2,}", "{1,3}?", "{0,1}"]
def pat(depth=0):
    n = random.randint(0, 4)
    items = []
    for _ in range(n):
        r = random.random()
        if r < 0.25 and depth < 3:
            kind = random.choice(["(", "(?:", "(?<n%d>" % random.randint(0, 99999), "(?i)", "(?-i)", "(?im)", "(?is:", "(?U)"])
            if kind.endswith(")"):
                items.append(kind)
                continue
            inner = pat(depth + 1)
            if random.random() < 0.4:
                inner += "|" + pat(depth + 1)
            a = kind + inner + ")"
        else:
            a = random.choice(ATOMS)
        items.append(a + random.choice(QUANT))
    s = "".join(items)
    if random.random() < 0.2:
        s += "|" + pat(depth + 1)
    return s
SYN = list("ab()[]{}|*+?^$.\\-,:<>=!PiU0123456789dwsbBAzxu") + ["(?", "(?P<", "{2,", "\\x{", "[^", "[:alpha:]"]
lines = []
for i in range(int(sys.argv[2])):
    if random.random() < 0.15:
        p = "".join(random.choice(SYN) for _ in range(random.randint(1, 8)))
        import re as _re
        if _re.search(r"[*+?}][*+]|[*+?}]\?[*+?{]|\\[<>p]|\[\[|&&|--|~~|\(\?[a-zA-Z]*x", p):
            continue
    else:
        p = pat()
    t = "".join(random.choice(["a", "b", "é", "É", "日", "σ", "Σ", "ς", "k", "K", "S", " ", "\n", "1", "_"]) for _ in range(random.randint(0, 10)))
    lines.append(p + "\t" + t.replace("\n", "%n"))
print("\n".join(lines))

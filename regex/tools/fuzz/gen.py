import random, sys
random.seed(int(sys.argv[1]))
ATOMS = ["a", "b", "c", ".", "[ab]", "[^a]", "[a-c]", "\\b", "\\B", "^", "$", "\\w", "\\s", "\\d", "x", " ", "(?i:A)", "[[:alpha:]]"]
QUANT = ["", "", "", "*", "+", "?", "*?", "+?", "??", "{2}", "{1,2}", "{0,}", "{1,3}?"]
def pat(depth=0):
    n = random.randint(0, 4)
    items = []
    for _ in range(n):
        r = random.random()
        if r < 0.25 and depth < 3:
            kind = random.choice(["(", "(?:", "(?P<g%d>" % random.randint(0, 99999), "(?i)", "(?m)", "(?s)", "(?U)"])
            if kind in ("(?i)", "(?m)", "(?s)", "(?U)"):
                items.append(kind)
                continue
            inner = pat(depth + 1)
            if random.random() < 0.4:
                inner += "|" + pat(depth + 1)
            a = kind + inner + ")"
        else:
            a = random.choice(ATOMS)
        q = random.choice(QUANT)
        items.append(a + q)
    s = "".join(items)
    if random.random() < 0.2:
        s += "|" + pat(depth + 1)
    return s
lines = []
for i in range(int(sys.argv[2])):
    p = pat()
    t = "".join(random.choice("abcx \nA1") for _ in range(random.randint(0, 10)))
    lines.append(p + "\t" + t.replace("\n", "%n"))
print("\n".join(lines))

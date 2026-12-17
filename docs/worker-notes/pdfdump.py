import re, sys, zlib
d = open(sys.argv[1], "rb").read()
lines = []
for m in re.finditer(rb"stream\r?\n", d):
    s = m.end()
    e = d.find(b"endstream", s)
    try:
        t = zlib.decompress(d[s:e])
    except Exception:
        continue
    if b"Tj" not in t and b"TJ" not in t:
        continue
    cur = ""
    for ln in t.decode("latin-1").split("\n"):
        if ln.endswith(("TD", "Tm", "Td")):
            if cur.strip():
                lines.append(cur)
            cur = ""
        elif ln.endswith("Tj") or ln.endswith("TJ"):
            cur += "".join(a or "{"+b+"}" for a,b in re.findall(r"\(((?:\\.|[^\\)])*)\)|<([0-9A-Fa-f]+)>", ln))
    lines.append(cur)
    lines.append("=====PAGE=====")
import collections; txt="\n".join(lines); print(collections.Counter(c for c in txt if ord(c)>126 or (ord(c)<32 and c!="\n"))); open(sys.argv[2], "w").write(re.sub("[\x80-\x9f]", "~", txt))

import re, sys, zlib
d = open(sys.argv[1], "rb").read()
out = []
for m in re.finditer(rb"stream\r?\n", d):
    s = m.end()
    e = d.find(b"endstream", s)
    try:
        t = zlib.decompress(d[s:e])
    except Exception:
        continue
    if b"Tj" in t or b"TJ" in t:
        out.append(t)
print(len(out), "text streams")
open(sys.argv[2], "wb").write(b"\n%%%%\n".join(out))

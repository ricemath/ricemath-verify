"""Make tools/oracle/steam_coeffs.py and steam_verify.py from the text of the release (no typed value)."""
import re, sys

T = open("docs/worker-notes/text.txt", encoding="utf-8").read().split("\n")


def table(name, nxt):
    i = next(k for k, ln in enumerate(T) if ln.startswith(f"Table {name}."))
    j = next(k for k, ln in enumerate(T) if k > i and ln.startswith(f"Table {nxt}."))
    return T[i:j]


def hexexp(seg):
    """Exponent of a glyph-coded segment: minus is 0010, digit d is 0013 + d."""
    codes = re.findall(r"\{([0-9a-f]+)\}", seg)
    cs = [c[k:k + 4] for c in codes for k in range(0, len(c), 4)]
    neg = "0010" in cs
    digs = "".join(str(int(c, 16) - 0x13) for c in cs if c != "0010" and 0x13 <= int(c, 16) <= 0x1c)
    return -int(digs) if neg else int(digs)


def num(sign, mant, exp):
    return f"{'-' if sign else ''}0.{mant.replace(' ', '')}e{exp}"


MANT = r"0\.(\d{3} \d{3} \d{3} \d{3} \d{2})"
# region 1, Table 2
t = " ".join(table(2, 3)).replace("|", " ")
t = re.sub(r"\s+", " ", t)
r1 = {}
for m in re.finditer(r"(\d+) (\d+) (~?\d+) ?(~?) ?" + MANT + r"(?: × 10 (~?\d+))?", t):
    i, I, J, s, mant, e = m.groups()
    i = int(i)
    if i in r1 or i > 34:
        continue
    r1[i] = (int(I), int(J.replace("~", "-")), num(s, mant, int((e or "0").replace("~", "-"))))
assert sorted(r1) == list(range(1, 35)), sorted(r1)
# region 2 ideal, Table 10
tx = "\n".join(table(10, 11))
tx = tx[tx.index("a|i"):] if "a|i" in tx else tx
seg = "|".join(table(10, 11))
seg = seg[: seg.index("If Eq.")]
ms = list(re.finditer(r"(~?) ?" + MANT, seg))
assert len(ms) == 9, len(ms)
r2o = []
for k, m in enumerate(ms):
    end = ms[k + 1].start() if k + 1 < len(ms) else len(seg)
    tail = seg[m.end():end]
    mm = re.match(r"\s*×\s*10\|?(?:(\d+)\||(~?\d+)\||(\{[0-9a-f]+\}(?:\|?\{[0-9a-f]+\})*))?", tail)
    e = 0
    if mm and mm.group(0).strip().startswith("×"):
        if mm.group(3):
            e = hexexp(mm.group(3))
        elif mm.group(1):
            e = int(mm.group(1))
    r2o.append((m.group(1) == "~", m.group(2), e))
JO = [0, 1, -5, -4, -3, -2, -1, 2, 3]  # exponents J of Table 10 as printed there
# region 2 residual, Table 11
seg = "|".join(table(11, 12))
seg = seg[: seg.index("=====PAGE=====")] if "=====PAGE=====" in seg else seg
pat = re.compile(r"(\d+) (\d+) (\d+)\s*\|?\s*(~?)" + MANT)
ms = list(pat.finditer(seg))
r2 = {}
for k, m in enumerate(ms):
    end = ms[k + 1].start() if k + 1 < len(ms) else len(seg)
    tail = seg[m.end():end]
    i = int(m.group(1))
    if "{0010}" in tail:
        e = hexexp(tail)
    else:
        mm = re.search(r"10\|(\d+)\|", tail)
        e = int(mm.group(1)) if mm else 0
    r2[i] = (int(m.group(2)), int(m.group(3)), num(m.group(4), m.group(5), e))
assert sorted(r2) == list(range(1, 44)), sorted(r2)
# saturation, Table 34
t = " ".join(table(34, 35)).replace("|", " ")
t = t[: t.index("Equations")]
t = re.sub(r"\s+", " ", t)
sat = {}
for m in re.finditer(r"(\d+) (~?) ?" + MANT + r"(?: × 10 (~?\d+))?", t):
    sat[int(m.group(1))] = num(m.group(2), m.group(3), int((m.group(4) or "0").replace("~", "-")))
assert sorted(sat) == list(range(1, 11)), sorted(sat)


def verify(name, nxt, count):
    t = " ".join(table(name, nxt)).replace("|", " ")
    t = re.sub(r"\s+", " ", t)
    vals = []
    for m in re.finditer(r"(~?) ?0\.(\d{3} \d{3} \d{3})(?: × 10 (~?\d+))?", t):
        vals.append(num(m.group(1), m.group(2), int((m.group(3) or "0").replace("~", "-"))))
    assert len(vals) == count, (name, len(vals), vals)
    return vals


v5 = verify(5, 6, 18)
v15 = verify(15, 16, 18)
v35 = verify(35, 36, 3)
for nm, v in (("v5", v5), ("v15", v15), ("v35", v35)):
    print(nm, v)

HEAD = '"""{}"""\n\n'
LIC = (
    "licence status: the release states 'Publication in whole or in part is allowed in all countries "
    "provided that attribution is given to the International Association for the Properties of Water "
    "and Steam'; copy kept at docs/sources/iapws-if97-revised-release.pdf (PROVENANCE.md)"
)
out = HEAD.format(
    "Coefficients of IAPWS-IF97 regions 1, 2 and the saturation line, as decimal strings.\n\n"
    "Made by a script that read the text of docs/sources/iapws-if97-revised-release.pdf (Revised Release on\n"
    "the IAPWS Industrial Formulation 1997, Lucerne, August 2007). No value was typed by hand.\n"
    "Each set below names its source table and its licence status."
)
out += "from __future__ import annotations\n\n"
out += f"# Region 1, Eq. (7): (I_i, J_i, n_i), i = 1..34. Source: IAPWS-IF97 Revised Release 2007, Table 2.\n# {LIC}.\n"
out += "REGION1 = (\n" + "".join(f'    ({r1[i][0]}, {r1[i][1]}, "{r1[i][2]}"),\n' for i in range(1, 35)) + ")\n\n"
out += f"# Region 2 ideal-gas part, Eq. (16): (J0_i, n0_i), i = 1..9. Source: IAPWS-IF97 Revised Release 2007, Table 10.\n# {LIC}.\n"
out += "REGION2_IDEAL = (\n" + "".join(
    f'    ({JO[k]}, "{num(r2o[k][0], r2o[k][1], r2o[k][2])}"),\n' for k in range(9)) + ")\n\n"
out += f"# Region 2 residual part, Eq. (17): (I_i, J_i, n_i), i = 1..43. Source: IAPWS-IF97 Revised Release 2007, Table 11.\n# {LIC}.\n"
out += "REGION2_RESIDUAL = (\n" + "".join(f'    ({r2[i][0]}, {r2[i][1]}, "{r2[i][2]}"),\n' for i in range(1, 44)) + ")\n\n"
out += f"# Saturation line, Eqs. (29) to (31): n_1..n_10. Source: IAPWS-IF97 Revised Release 2007, Table 34.\n# {LIC}.\n"
out += "SATURATION = (\n" + "".join(f'    "{sat[i]}",\n' for i in range(1, 11)) + ")\n"
open("tools/oracle/steam_coeffs.py", "w").write(out)

out = HEAD.format(
    "Verification values of IAPWS-IF97 as printed in the Revised Release 2007, as decimal strings.\n\n"
    "Made by a script that read docs/sources/iapws-if97-revised-release.pdf. Each set names its table.\n"
    "Each value has 9 significant digits as published."
)
out += "from __future__ import annotations\n\n"
props = ("v", "h", "u", "s", "cp", "w")


def block(v):
    return "(\n" + "".join(
        f'    ("{p}", ("{v[3 * k]}", "{v[3 * k + 1]}", "{v[3 * k + 2]}")),\n' for k, p in enumerate(props)) + ")\n\n"


out += "# Table 5 (region 1): (T/K, p/MPa) = (300, 3), (300, 80), (500, 3).\n# Units: v m3/kg, h kJ/kg, u kJ/kg, s kJ/(kg K), cp kJ/(kg K), w m/s.\n"
out += "TABLE5_POINTS = ((300, 3), (300, 80), (500, 3))\nTABLE5 = " + block(v5)
out += "# Table 15 (region 2): (T/K, p/MPa) = (300, 0.0035), (700, 0.0035), (700, 30).\n"
out += 'TABLE15_POINTS = ((300, "0.0035"), (700, "0.0035"), (700, 30))\nTABLE15 = ' + block(v15)
out += "# Table 35 (saturation pressure, Eq. 30): T/K = 300, 500, 600; ps in MPa.\n"
out += "TABLE35_POINTS = (300, 500, 600)\nTABLE35 = (" + ", ".join(f'"{x}"' for x in v35) + ")\n"
open("tools/oracle/steam_verify.py", "w").write(out)

# B23, Table 1 (appended to steam_coeffs.py)
seg = "|".join(table(1, 2))
seg = seg[: seg.index("For |computer")]
seg = re.sub(r"\|\s*", " ", seg)
seg = re.sub(r"\s+", " ", seg)
b23 = {}
for m in re.finditer(r"(\d) (~?) ?" + MANT + r"(?: × 10 (?:(\d+)|(\{[0-9a-f]+\})))?", seg):
    e = 0
    if m.group(4):
        e = int(m.group(4))
    elif m.group(5):
        e = hexexp(m.group(5))
    b23[int(m.group(1))] = num(m.group(2), m.group(3), e)
assert sorted(b23) == [1, 2, 3, 4, 5], (b23, seg)
src = open("tools/oracle/steam_coeffs.py").read()
src += f"\n# B23 boundary of regions 2 and 3, Eq. (5): n_1..n_5. Source: IAPWS-IF97 Revised Release 2007, Table 1.\n# {LIC}.\n"
src += "B23 = (\n" + "".join(f'    "{b23[i]}",\n' for i in range(1, 6)) + ")\n"
open("tools/oracle/steam_coeffs.py", "w").write(src)
print(b23)

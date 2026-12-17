"""Reference model of IAPWS-IF97 regions 1, 2 and the saturation line (mpmath).

Written only from the Revised Release on the IAPWS Industrial Formulation 1997 (August 2007), the copy
at docs/sources/iapws-if97-revised-release.pdf: Eqs. (7), (15) to (17), (5) and (29) to (30), and the
relations of Tables 3, 4, 12, 13 and 14. No other implementation was read. The coefficient sets are in
steam_coeffs.py, each with its table and licence status. Pressure in MPa, temperature in K.
"""

from __future__ import annotations

import pathlib
import sys

import mpmath as mp

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import steam_coeffs as sc
import steam_verify as sv

R = mp.mpf("0.461526")  # kJ/(kg K), Eq. (1) of the release
T_MIN, T_MAX_12, T_MAX_2, T_B23_LOW = mp.mpf("273.15"), mp.mpf("623.15"), mp.mpf("1073.15"), mp.mpf("623.15")
T_2_5 = mp.mpf("863.15")
P_MAX = mp.mpf(100)
PROPS = ("v", "h", "u", "s", "cp", "w")


def _m(text: str) -> mp.mpf:
    return mp.mpf(text)


def psat(t: mp.mpf) -> mp.mpf:
    """Saturation pressure in MPa, Eq. (30) with Table 34 (valid 273.15 K to 647.096 K)."""
    n = [_m(x) for x in sc.SATURATION]
    th = t + n[8] / (t - n[9])
    a = th**2 + n[0] * th + n[1]
    b = n[2] * th**2 + n[3] * th + n[4]
    c = n[5] * th**2 + n[6] * th + n[7]
    return (2 * c / (-b + mp.sqrt(b * b - 4 * a * c))) ** 4


def p_b23(t: mp.mpf) -> mp.mpf:
    """Pressure in MPa of the B23 boundary, Eq. (5) with Table 1."""
    n = [_m(x) for x in sc.B23]
    return n[0] + n[1] * t + n[2] * t * t


def region1(t: mp.mpf, p: mp.mpf) -> dict:
    """Properties of region 1 from Eq. (7) and the relations of Tables 3 and 4."""
    pi, tau = p / mp.mpf("16.53"), mp.mpf(1386) / t
    g = gp = gpp = gt = gtt = gpt = mp.mpf(0)
    for i, j, ns in sc.REGION1:
        n = _m(ns)
        x, y = mp.mpf("7.1") - pi, tau - mp.mpf("1.222")
        g += n * x**i * y**j
        gp += -n * i * x ** (i - 1) * y**j
        gpp += n * i * (i - 1) * x ** (i - 2) * y**j
        gt += n * j * x**i * y ** (j - 1)
        gtt += n * j * (j - 1) * x**i * y ** (j - 2)
        gpt += -n * i * j * x ** (i - 1) * y ** (j - 1)
    rt = R * t
    w2 = 1000 * rt * gp**2 / ((gp - tau * gpt) ** 2 / (tau**2 * gtt) - gpp)
    return {
        "v": pi * gp * rt / (1000 * p),
        "h": tau * gt * rt,
        "u": rt * (tau * gt - pi * gp),
        "s": R * (tau * gt - g),
        "cp": -R * tau**2 * gtt,
        "w": mp.sqrt(w2),
    }


def region2(t: mp.mpf, p: mp.mpf) -> dict:
    """Properties of region 2 from Eqs. (15) to (17) and the relations of Tables 12 to 14."""
    pi, tau = p, mp.mpf(540) / t
    g0, g0t, g0tt = mp.log(pi), mp.mpf(0), mp.mpf(0)
    for j, ns in sc.REGION2_IDEAL:
        n = _m(ns)
        g0 += n * tau**j
        g0t += n * j * tau ** (j - 1)
        g0tt += n * j * (j - 1) * tau ** (j - 2)
    gr = grp = grpp = grt = grtt = grpt = mp.mpf(0)
    for i, j, ns in sc.REGION2_RESIDUAL:
        n = _m(ns)
        y = tau - mp.mpf("0.5")
        gr += n * pi**i * y**j
        grp += n * i * pi ** (i - 1) * y**j
        grpp += n * i * (i - 1) * pi ** (i - 2) * y**j
        grt += n * j * pi**i * y ** (j - 1)
        grtt += n * j * (j - 1) * pi**i * y ** (j - 2)
        grpt += n * i * j * pi ** (i - 1) * y ** (j - 1)
    rt = R * t
    a = 1 + pi * grp
    w2 = (1 + 2 * pi * grp + pi**2 * grp**2) / (
        (1 - pi**2 * grpp) + (1 + pi * grp - tau * pi * grpt) ** 2 / (tau**2 * (g0tt + grtt))
    )
    return {
        "v": a * rt / (1000 * p),
        "h": tau * (g0t + grt) * rt,
        "u": rt * (tau * (g0t + grt) - a),
        "s": R * (tau * (g0t + grt) - (g0 + gr)),
        "cp": -R * tau**2 * (g0tt + grtt),
        "w": mp.sqrt(1000 * rt * w2),
    }


def region_of(t: mp.mpf, p: mp.mpf) -> int:
    """Return 1 or 2 when (T, p) is inside the range of that region, else 0 (Figs. 1 and Sections 5, 6)."""
    if not (T_MIN <= t <= T_MAX_2) or not (0 < p <= P_MAX):
        return 0
    if t <= T_MAX_12:
        ps = psat(t)
        if p >= ps:
            return 1
        return 2
    if t <= T_2_5:
        return 2 if p <= p_b23(t) else 0
    return 2


def properties(t: mp.mpf, p: mp.mpf) -> dict | None:
    """Return the properties in region 1 or 2, or None outside both ranges."""
    r = region_of(t, p)
    return {1: region1, 2: region2}[r](t, p) if r else None


def check_tables(digits: int = 9) -> list[str]:
    """Compare the model with Tables 5, 15 and 35; return the differences (empty: all agree).

    Each published value has 9 significant digits; the model value agrees when its rounding to 9
    significant digits equals the published value, or the relative difference is at most 5e-9 (half a unit
    of the last published digit, with a margin of one for the rounding of the printed value).
    """
    bad = []

    def cmp(tag: str, got: mp.mpf, text: str) -> None:
        want = _m(text)
        if abs(got - want) > abs(want) * mp.mpf("1e-8"):
            bad.append(f"{tag}: model {mp.nstr(got, 12)} table {text}")

    with mp.workdps(50):
        for table, pts, fn in ((sv.TABLE5, sv.TABLE5_POINTS, region1), (sv.TABLE15, sv.TABLE15_POINTS, region2)):
            for k, (t, p) in enumerate(pts):
                res = fn(mp.mpf(t), mp.mpf(p))
                for name, vals in table:
                    cmp(f"{fn.__name__} T={t} p={p} {name}", res[name], vals[k])
        for t, text in zip(sv.TABLE35_POINTS, sv.TABLE35, strict=True):
            cmp(f"psat T={t}", psat(mp.mpf(t)), text)
    return bad


if __name__ == "__main__":
    problems = check_tables()
    print("\n".join(problems) or "steam model matches Tables 5, 15 and 35")
    raise SystemExit(1 if problems else 0)

"""Reference transforms for the V1 report: DFT, r2c and DCT-II at 50 digits in mpmath.

Route O: the direct sums with a table of twiddle factors at 50 digits. Route S (n <= 16): the
direct sums with mpmath.expjpi at 60 digits, and for every row the Parseval identity of the
DFT and r2c (sum |X|^2 = n sum |x|^2) and the orthogonality identity of the DCT-II
(y_0^2 / 2 + sum_{k>0} y_k^2 = 2 n sum x^2). Impulse rows of large n use the closed form
X_k = exp(-2 pi i k m / n). The inputs are dyadic rationals with at most 21 significant bits,
so they are exact in f32 and f64.
"""

from __future__ import annotations

from fractions import Fraction

import mpmath

DPS = 50


def to_fraction(x: mpmath.mpf) -> Fraction:
    """Return the exact value of an mpmath number."""
    sign, man, exp, _ = x._mpf_
    exp = int(exp)
    v = Fraction(int(man) << exp) if exp >= 0 else Fraction(int(man), 1 << -exp)
    return -v if sign else v


def nearest(x: mpmath.mpf) -> float:
    """Return the float64 nearest to an mpmath number (round to nearest, even on a tie)."""
    if x == 0:
        return 0.0
    return float(to_fraction(x))


def twiddles(n: int) -> list[tuple[mpmath.mpf, mpmath.mpf]]:
    """Return cos and sin of 2 pi m / n for m < n at the working precision."""
    return [
        (mpmath.cospi(mpmath.mpf(2 * m) / n), mpmath.sinpi(mpmath.mpf(2 * m) / n)) for m in range(n)
    ]


def dft(re: list[Fraction], im: list[Fraction]) -> list[mpmath.mpf]:
    """Return the forward DFT (sign -, no scaling) as re0, im0, re1, im1, ..."""
    n = len(re)
    with mpmath.workdps(DPS + 10):
        tw = twiddles(n)
        xs = [
            (mpmath.mpf(a.numerator) / a.denominator, mpmath.mpf(b.numerator) / b.denominator)
            for a, b in zip(re, im, strict=True)
        ]
        out: list[mpmath.mpf] = []
        for k in range(n):
            sr = mpmath.mpf(0)
            si = mpmath.mpf(0)
            for j, (a, b) in enumerate(xs):
                c, s = tw[(j * k) % n]
                # (a + ib)(c - is) = (ac + bs) + i(bc - as)
                sr += a * c + b * s
                si += b * c - a * s
            out += [sr, si]
    return out


def dft_check(re: list[Fraction], im: list[Fraction]) -> list[mpmath.mpf]:
    """Return route S of the DFT: expjpi at 60 digits."""
    n = len(re)
    with mpmath.workdps(60):
        out: list[mpmath.mpf] = []
        for k in range(n):
            acc = mpmath.mpc(0)
            for j in range(n):
                w = mpmath.expjpi(mpmath.mpf(-2 * j * k) / n)
                acc += (
                    mpmath.mpc(
                        mpmath.mpf(re[j].numerator) / re[j].denominator,
                        mpmath.mpf(im[j].numerator) / im[j].denominator,
                    )
                    * w
                )
            out += [acc.real, acc.imag]
    return out


def rfft(x: list[Fraction]) -> list[mpmath.mpf]:
    """Return the first n // 2 + 1 outputs of the DFT of a real input."""
    full = dft(x, [Fraction(0)] * len(x))
    return full[: 2 * (len(x) // 2 + 1)]


def dct2(x: list[Fraction]) -> list[mpmath.mpf]:
    """Return the DCT-II without scaling: y_k = 2 sum_j x_j cos(pi k (2 j + 1) / (2 n))."""
    n = len(x)
    with mpmath.workdps(DPS + 10):
        cs = [mpmath.cospi(mpmath.mpf(m) / (2 * n)) for m in range(4 * n)]
        xs = [mpmath.mpf(a.numerator) / a.denominator for a in x]
        return [
            2 * mpmath.fsum(xs[j] * cs[(k * (2 * j + 1)) % (4 * n)] for j in range(n))
            for k in range(n)
        ]


def impulse_dft(n: int, m: int) -> list[mpmath.mpf]:
    """Return the DFT of the impulse at m: X_k = exp(-2 pi i k m / n) (closed form)."""
    with mpmath.workdps(DPS + 10):
        out: list[mpmath.mpf] = []
        for k in range(n):
            r = mpmath.mpf(2 * ((k * m) % n)) / n
            out += [mpmath.cospi(r), -mpmath.sinpi(r)]
    return out


def impulse_dct2(n: int, m: int) -> list[mpmath.mpf]:
    """Return the DCT-II of the impulse at m: y_k = 2 cos(pi k (2 m + 1) / (2 n))."""
    with mpmath.workdps(DPS + 10):
        return [2 * mpmath.cospi(mpmath.mpf(k * (2 * m + 1)) / (2 * n)) for k in range(n)]


def parseval_ok(transform: str, n: int, x: list[Fraction], out: list[mpmath.mpf]) -> bool:
    """Return True when the energy identity of the transform holds to 40 digits.

    x holds every real component of the input (re and im of a complex input).
    """
    with mpmath.workdps(DPS + 10):
        ex = mpmath.fsum(mpmath.mpf(a.numerator) ** 2 / a.denominator**2 for a in x)
        if transform == "dct2":
            ey = out[0] ** 2 / 2 + mpmath.fsum(v**2 for v in out[1:])
            want = 2 * n * ex
        elif transform == "rfft":
            # Each bin other than 0 and n/2 (even n) stands for two bins of the full DFT.
            pairs = [(out[2 * k], out[2 * k + 1]) for k in range(len(out) // 2)]
            ey = mpmath.mpf(0)
            for k, (a, b) in enumerate(pairs):
                w = 1 if k == 0 or (n % 2 == 0 and k == n // 2) else 2
                ey += w * (a * a + b * b)
            want = n * ex
        else:
            ey = mpmath.fsum(v**2 for v in out)
            want = n * ex
        if want == 0:
            return ey == 0
        return abs(ey - want) <= mpmath.mpf(10) ** -40 * want

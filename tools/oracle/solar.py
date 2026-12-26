"""SPA oracle from Reda and Andreas, NREL/TP-560-34302 (January 2008).

Read directly: sections 3.1-3.15, Tables A4.2/A4.3 and Appendix A.5.
Stated uncertainty: +/-0.0003 degrees, years -2000 to 6000 (Abstract).
Only the report's equations and numerical tables are used, not its C software.
Source: https://docs.nlr.gov/docs/fy08osti/34302.pdf; publicly available US DOE report;
its NOTICE provides no explicit software licence grant. No software copied.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import TYPE_CHECKING

from mpmath import mp

if TYPE_CHECKING:
    from mpmath.ctx_mp_python import _mpf

# Table A4.2: A, B, C rows separated by semicolons; source/licence above.

L0 = """175347046 0 0;3341656 4.6692568 6283.07585;34894 4.6261 12566.1517;
3497 2.7441 5753.3849;3418 2.8289 3.5231;3136 3.6277 77713.7715;
2676 4.4181 7860.4194;2343 6.1352 3930.2097;1324 0.7425 11506.7698;
1273 2.0371 529.691;1199 1.1096 1577.3435;990 5.233 5884.927;902 2.045 26.298;
857 3.508 398.149;780 1.179 5223.694;753 2.533 5507.553;505 4.583 18849.228;
492 4.205 775.523;357 2.92 0.067;317 5.849 11790.629;284 1.899 796.298;
271 0.315 10977.079;243 0.345 5486.778;206 4.806 2544.314;205 1.869 5573.143;
202 2.458 6069.777;156 0.833 213.299;132 3.411 2942.463;126 1.083 20.775;
115 0.645 0.98;103 0.636 4694.003;102 0.976 15720.839;102 4.267 7.114;
99 6.21 2146.17;98 0.68 155.42;86 5.98 161000.69;85 1.3 6275.96;85 3.67 71430.7;
80 1.81 17260.15;79 3.04 12036.46;75 1.76 5088.63;74 3.5 3154.69;74 4.68 801.82;
70 0.83 9437.76;62 3.98 8827.39;61 1.82 7084.9;57 2.78 6286.6;56 4.39 14143.5;
56 3.47 6279.55;52 0.19 12139.55;52 1.33 1748.02;51 0.28 5856.48;49 0.49 1194.45;
41 5.37 8429.24;41 2.4 19651.05;39 6.17 10447.39;37 6.04 10213.29;37 2.57 1059.38;
36 1.71 2352.87;36 1.78 6812.77;33 0.59 17789.85;30 0.44 83996.85;30 2.74 1349.87;
25 3.16 4690.48"""
L1 = """628331966747 0 0;206059 2.678235 6283.07585;4303 2.6351 12566.1517;425 1.59 3.523;
119 5.796 26.298;109 2.966 1577.344;93 2.59 18849.23;72 1.14 529.69;68 1.87 398.15;
67 4.41 5507.55;59 2.89 5223.69;56 2.17 155.42;45 0.4 796.3;36 0.47 775.52;
29 2.65 7.11;21 5.34 0.98;19 1.85 5486.78;19 4.97 213.3;17 2.99 6275.96;
16 0.03 2544.31;16 1.43 2146.17;15 1.21 10977.08;12 2.83 1748.02;12 3.26 5088.63;
12 5.27 1194.45;12 2.08 4694;11 0.77 553.57;10 1.3 6286.6;10 4.24 1349.87;
9 2.7 242.73;9 5.64 951.72;8 5.3 2352.87;6 2.65 9437.76;6 4.67 4690.48"""
L2 = """52919 0 0;8720 1.0721 6283.0758;309 0.867 12566.152;27 0.05 3.52;16 5.19 26.3;
16 3.68 155.42;10 0.76 18849.23;9 2.06 77713.77;7 0.83 775.52;5 4.66 1577.34;
4 1.03 7.11;4 3.44 5573.14;3 5.14 796.3;3 6.05 5507.55;3 1.19 242.73;3 6.12 529.69;
3 0.31 398.15;3 2.28 553.57;2 4.38 5223.69;2 3.75 0.98"""
L3 = """289 5.844 6283.076;35 0 0;17 5.49 12566.15;3 5.2 155.42;1 4.72 3.52;1 5.3 18849.23;
1 5.97 242.73"""
L4 = """114 3.142 0;8 4.13 6283.08;1 3.84 12566.15"""
L5 = """1 3.14 0"""
B0 = """280 3.199 84334.662;102 5.422 5507.553;80 3.88 5223.69;44 3.7 2352.87;32 4 1577.34"""
B1 = """9 3.9 5507.55;6 1.73 5223.69"""
R0 = """100013989 0 0;1670700 3.0984635 6283.07585;13956 3.05525 12566.1517;
3084 5.1985 77713.7715;1628 1.1739 5753.3849;1576 2.8469 7860.4194;
925 5.453 11506.77;542 4.564 3930.21;472 3.661 5884.927;346 0.964 5507.553;
329 5.9 5223.694;307 0.299 5573.143;243 4.273 11790.629;212 5.847 1577.344;
186 5.022 10977.079;175 3.012 18849.228;110 5.055 5486.778;98 0.89 6069.78;
86 5.69 15720.84;86 1.27 161000.69;65 0.27 17260.15;63 0.92 529.69;57 2.01 83996.85;
56 5.24 71430.7;49 3.25 2544.31;47 2.58 775.52;45 5.54 9437.76;43 6.01 6275.96;
39 5.36 4694;38 2.39 8827.39;37 0.83 19651.05;37 4.9 12139.55;36 1.67 12036.46;
35 1.84 2942.46;33 0.24 7084.9;32 0.18 5088.63;32 1.78 398.15;28 1.21 6286.6;
28 1.9 6279.55;26 4.59 10447.39"""
R1 = """103019 1.10749 6283.07585;1721 1.0644 12566.1517;702 3.142 0;32 1.02 18849.23;
31 2.84 5507.55;25 1.32 5223.69;18 1.42 1577.34;10 5.91 10977.08;9 1.42 6275.96;
9 0.27 5486.78"""
R2 = """4359 5.7846 6283.0758;124 5.579 12566.152;12 3.14 0;9 3.63 77713.77;6 1.87 5573.14;
3 5.47 18849.23"""
R3 = """145 4.273 6283.076;7 3.92 12566.15"""
R4 = """4 2.56 6283.08"""

# Table A4.3: Y0..Y4, a, b, c, d; blank coefficients are zero.

NUTATION = """0 0 0 0 1 -171996 -174.2 92025 8.9;-2 0 0 2 2 -13187 -1.6 5736 -3.1;
0 0 0 2 2 -2274 -0.2 977 -0.5;0 0 0 0 2 2062 0.2 -895 0.5;
0 1 0 0 0 1426 -3.4 54 -0.1;0 0 1 0 0 712 0.1 -7 0;-2 1 0 2 2 -517 1.2 224 -0.6;
0 0 0 2 1 -386 -0.4 200 0;0 0 1 2 2 -301 0 129 -0.1;-2 -1 0 2 2 217 -0.5 -95 0.3;
-2 0 1 0 0 -158 0 0 0;-2 0 0 2 1 129 0.1 -70 0;0 0 -1 2 2 123 0 -53 0;
2 0 0 0 0 63 0 0 0;0 0 1 0 1 63 0.1 -33 0;2 0 -1 2 2 -59 0 26 0;
0 0 -1 0 1 -58 -0.1 32 0;0 0 1 2 1 -51 0 27 0;-2 0 2 0 0 48 0 0 0;
0 0 -2 2 1 46 0 -24 0;2 0 0 2 2 -38 0 16 0;0 0 2 2 2 -31 0 13 0;0 0 2 0 0 29 0 0 0;
-2 0 1 2 2 29 0 -12 0;0 0 0 2 0 26 0 0 0;-2 0 0 2 0 -22 0 0 0;0 0 -1 2 1 21 0 -10 0;
0 2 0 0 0 17 -0.1 0 0;2 0 -1 0 1 16 0 -8 0;-2 2 0 2 2 -16 0.1 7 0;
0 1 0 0 1 -15 0 9 0;-2 0 1 0 1 -13 0 7 0;0 -1 0 0 1 -12 0 6 0;0 0 2 -2 0 11 0 0 0;
2 0 -1 2 1 -10 0 5 0;2 0 1 2 2 -8 0 3 0;0 1 0 2 2 7 0 -3 0;-2 1 1 0 0 -7 0 0 0;
0 -1 0 2 2 -7 0 3 0;2 0 0 2 1 -7 0 3 0;2 0 1 0 0 6 0 0 0;-2 0 2 2 2 6 0 -3 0;
-2 0 1 2 1 6 0 -3 0;2 0 -2 0 1 -6 0 3 0;2 0 0 0 1 -6 0 3 0;0 -1 1 0 0 5 0 0 0;
-2 -1 0 2 1 -5 0 3 0;-2 0 0 0 1 -5 0 3 0;0 0 2 2 1 -5 0 3 0;-2 0 2 0 1 4 0 0 0;
-2 1 0 2 1 4 0 0 0;0 0 1 -2 0 4 0 0 0;-1 0 1 0 0 -4 0 0 0;-2 1 0 0 0 -4 0 0 0;
1 0 0 0 0 -4 0 0 0;0 0 1 2 0 3 0 0 0;0 0 -2 2 2 -3 0 0 0;-1 -1 1 0 0 -3 0 0 0;
0 1 1 0 0 -3 0 0 0;0 -1 1 2 2 -3 0 0 0;2 -1 -1 2 2 -3 0 0 0;0 0 3 2 2 -3 0 0 0;
2 -1 0 2 2 -3 0 0 0"""


@dataclass(frozen=True)
class Site:
    """SPA inputs: UT Julian day, TT-UT seconds, degrees east/north, m, mbar, Celsius.

    Calendar conversion follows report section 3.1; years -2000..6000.
    Longitude lies in [-180, 180], latitude in [-90, 90]. Atmospheric inputs
    must represent the site; this reference model is not a public crate API.
    """

    jd: str
    delta_t: str
    longitude: str
    latitude: str
    height: str
    pressure: str
    temperature: str


def julian_day(year: int, month: int, day: str, timezone: str = "0") -> str:
    """Apply section 3.1.1 Eq. 4, with fractional local day and timezone hours."""
    with mp.workdps(60):
        if month <= 2:
            year -= 1
            month += 12
        jd = int(mp.mpf("365.25") * (year + 4716))
        jd += int(mp.mpf("30.6001") * (month + 1))
        jd += mp.mpf(day) - mp.mpf("1524.5") - mp.mpf(timezone) / 24
        if jd > 2299160:
            century = int(mp.mpf(year) / 100)
            jd += 2 - century + int(mp.mpf(century) / 4)
        return str(mp.nstr(jd, 60))


def polynomial(coefficients: tuple[str, ...], x: _mpf) -> _mpf:
    """Evaluate ascending decimal coefficients without binary64 conversion."""
    return mp.polyval([mp.mpf(c) for c in reversed(coefficients)], x)


def periodic(tables: tuple[str, ...], jme: _mpf) -> _mpf:
    """Evaluate Eqs. 9-11 and the analogous latitude/radius series."""
    sums = []
    for table in tables:
        rows = [tuple(map(mp.mpf, row.split())) for row in table.replace("\n", "").split(";")]
        sums.append(mp.fsum(a * mp.cos(b + c * jme) for a, b, c in rows))
    return mp.fdiv(mp.fsum(s * mp.power(jme, i) for i, s in enumerate(sums)), 100000000)


def nutation(jce: _mpf) -> tuple[_mpf, _mpf]:
    """Apply Eqs. 15-23 and all 63 terms of Table A4.3."""
    # Polynomial coefficients from Eqs. 15-19; report NOTICE as above.
    x = [
        polynomial(("297.85036", "445267.111480", "-0.0019142"), jce)
        + mp.power(jce, 3) / 189474,
        polynomial(("357.52772", "35999.050340", "-0.0001603"), jce)
        - mp.power(jce, 3) / 300000,
        polynomial(("134.96298", "477198.867398", "0.0086972"), jce)
        + mp.power(jce, 3) / 56250,
        polynomial(("93.27191", "483202.017538", "-0.0036825"), jce)
        + mp.power(jce, 3) / 327270,
        polynomial(("125.04452", "-1934.136261", "0.0020708"), jce)
        + mp.power(jce, 3) / 450000,
    ]
    longitude, obliquity = [], []
    for row in NUTATION.replace("\n", "").split(";"):
        y0, y1, y2, y3, y4, a, b, c, d = map(mp.mpf, row.split())
        angle = mp.radians(mp.fsum(v * y for v, y in zip(x, (y0, y1, y2, y3, y4), strict=True)))
        longitude.append((a + b * jce) * mp.sin(angle))
        obliquity.append((c + d * jce) * mp.cos(angle))
    return mp.fdiv(mp.fsum(longitude), 36000000), mp.fdiv(mp.fsum(obliquity), 36000000)


def spa(site: Site, digits: int = 60) -> tuple[_mpf, _mpf]:
    """Return SPA azimuth east from north and refracted elevation, in degrees.

    NREL/TP-560-34302, sections 3.1-3.15: stated uncertainty +/-0.0003
    degrees over years -2000..6000. Below the horizon, refraction is zero
    as specified after Eq. 42. Computation uses decimal mpmath precision.
    """
    with mp.workdps(digits):
        jd, delta_t = mp.mpf(site.jd), mp.mpf(site.delta_t)
        jc = (jd - 2451545) / 36525
        jce = (jd + delta_t / 86400 - 2451545) / 36525
        jme = jce / 10
        longitude = mp.degrees(periodic((L0, L1, L2, L3, L4, L5), jme)) % 360
        beta = -periodic((B0, B1), jme)
        radius = mp.mpf(periodic((R0, R1, R2, R3, R4), jme))
        psi, deps = map(mp.mpf, nutation(jce))
        # Eq. 24 obliquity coefficients; report NOTICE as above.
        eps0 = mp.mpf(polynomial(("84381.448", "-4680.93", "-1.55", "1999.25", "-51.38",
                           "-249.67", "-39.05", "7.12", "27.87", "5.79", "2.45"), jme / 10))
        eps = mp.radians(eps0 / 3600 + deps)
        apparent = mp.radians(longitude + 180 + psi - mp.mpf("20.4898") / (3600 * radius))
        sidereal = (mp.mpf("280.46061837") + mp.mpf("360.98564736629") * (jd - 2451545)
                    + mp.mpf("0.000387933") * jc**2 - jc**3 / 38710000) % 360
        sidereal += psi * mp.cos(eps)
        alpha = mp.degrees(mp.atan2(mp.sin(apparent) * mp.cos(eps)
                                   - mp.tan(beta) * mp.sin(eps), mp.cos(apparent))) % 360
        dec = mp.asin(mp.sin(beta) * mp.cos(eps)
                      + mp.cos(beta) * mp.sin(eps) * mp.sin(apparent))
        hour = mp.radians((sidereal + mp.mpf(site.longitude) - alpha) % 360)
        lat = mp.radians(mp.mpf(site.latitude))
        parallax = mp.radians(mp.mpf("8.794") / (3600 * radius))
        u = mp.atan(mp.mpf("0.99664719") * mp.tan(lat))
        height = mp.mpf(site.height) / 6378140
        x = mp.cos(u) + height * mp.cos(lat)
        y = mp.mpf("0.99664719") * mp.sin(u) + height * mp.sin(lat)
        denominator = mp.cos(dec) - x * mp.sin(parallax) * mp.cos(hour)
        da = mp.atan2(-x * mp.sin(parallax) * mp.sin(hour), denominator)
        dec_top = mp.atan2((mp.sin(dec) - y * mp.sin(parallax)) * mp.cos(da), denominator)
        hour_top = hour - da
        e0 = mp.degrees(mp.asin(mp.sin(lat) * mp.sin(dec_top)
                               + mp.cos(lat) * mp.cos(dec_top) * mp.cos(hour_top)))
        refraction = mp.mpf(0)
        if e0 >= 0:
            angle = mp.radians(e0 + mp.mpf("10.3") / (e0 + mp.mpf("5.11")))
            refraction = (mp.mpf(site.pressure) / 1010 * 283 / (273 + mp.mpf(site.temperature))
                          * mp.mpf("1.02") / (60 * mp.tan(angle)))
        azimuth = (mp.degrees(mp.atan2(mp.sin(hour_top), mp.cos(hour_top) * mp.sin(lat)
                                      - mp.tan(dec_top) * mp.cos(lat))) + 180) % 360
        return azimuth, e0 + refraction


def example_site() -> Site:
    """Return Appendix A.5 inputs, including local time 12:30:30 and TZ=-7."""
    with mp.workdps(60):
        day = str(mp.nstr(17 + (mp.mpf(12) + mp.mpf(30) / 60 + mp.mpf(30) / 3600) / 24, 60))
    return Site(julian_day(2003, 10, day, "-7"), "67", "-105.1786", "39.742476",
                "1830.14", "820", "11")


def check_example() -> None:
    """Compare to printed Table A5.1 within the report's 0.0003 degree uncertainty."""
    with mp.workdps(60):
        azimuth, elevation = spa(example_site())
        assert abs(azimuth - mp.mpf("194.34024")) <= mp.mpf("0.0003")
        assert abs(elevation - (90 - mp.mpf("50.11162"))) <= mp.mpf("0.0003")

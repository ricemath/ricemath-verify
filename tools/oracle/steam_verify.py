"""Verification values of IAPWS-IF97 as printed in the Revised Release 2007, as decimal strings.

Made by a script that read docs/sources/iapws-if97-revised-release.pdf. Each set names its table.
Each value has 9 significant digits as published.
"""

from __future__ import annotations

# Table 5 (region 1): (T/K, p/MPa) = (300, 3), (300, 80), (500, 3).
# Units: v m3/kg, h kJ/kg, u kJ/kg, s kJ/(kg K), cp kJ/(kg K), w m/s.
TABLE5_POINTS = ((300, 3), (300, 80), (500, 3))
TABLE5 = (
    ("v", ("0.100215168e-2", "0.971180894e-3", "0.120241800e-2")),
    ("h", ("0.115331273e3", "0.184142828e3", "0.975542239e3")),
    ("u", ("0.112324818e3", "0.106448356e3", "0.971934985e3")),
    ("s", ("0.392294792e0", "0.368563852e0", "0.258041912e1")),
    ("cp", ("0.417301218e1", "0.401008987e1", "0.465580682e1")),
    ("w", ("0.150773921e4", "0.163469054e4", "0.124071337e4")),
)

# Table 15 (region 2): (T/K, p/MPa) = (300, 0.0035), (700, 0.0035), (700, 30).
TABLE15_POINTS = ((300, "0.0035"), (700, "0.0035"), (700, 30))
TABLE15 = (
    ("v", ("0.394913866e2", "0.923015898e2", "0.542946619e-2")),
    ("h", ("0.254991145e4", "0.333568375e4", "0.263149474e4")),
    ("u", ("0.241169160e4", "0.301262819e4", "0.246861076e4")),
    ("s", ("0.852238967e1", "0.101749996e2", "0.517540298e1")),
    ("cp", ("0.191300162e1", "0.208141274e1", "0.103505092e2")),
    ("w", ("0.427920172e3", "0.644289068e3", "0.480386523e3")),
)

# Table 35 (saturation pressure, Eq. 30): T/K = 300, 500, 600; ps in MPa.
TABLE35_POINTS = (300, 500, 600)
TABLE35 = ("0.353658941e-2", "0.263889776e1", "0.123443146e2")

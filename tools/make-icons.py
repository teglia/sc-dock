"""Draws SC Dock's icon set: original line glyphs on a 64-unit square.

Run from the repository root: python tools/make-icons.py
Writes tools/icons/<group>/<name>.svg and tools/brand/emblem.svg.
Nothing here is traced or copied from the game or from StarDeck.
"""
import math
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent
OUT = ROOT / "icons"

MINI_LOCK = '<rect x="22" y="31" width="20" height="14" rx="2"/>'
PADLOCK = '<rect x="30" y="36" width="24" height="18" rx="3"/>'
DOOR = '<path d="M24 56H10V8h30v14"/>'
CANISTER = '<rect x="18" y="16" width="28" height="40" rx="4"/><path d="M26 16V8h12v8"/>'
BULB = '<path d="M22 40a16 16 0 1 1 20 0v6H22zM26 54h12"/>'
HELMET = '<path d="M12 52V34a20 22 0 0 1 40 0v18z"/><rect x="20" y="28" width="24" height="12" rx="4"/>'


def sector(cx, cy, inner, outer, middle):
    """One blade of a radiation trefoil, 60 degrees wide."""
    def at(radius, degrees):
        angle = math.radians(degrees)
        return f"{cx + radius * math.cos(angle):.2f} {cy + radius * math.sin(angle):.2f}"
    a, b = middle - 30, middle + 30
    return (f'<path d="M{at(inner, a)}L{at(outer, a)}A{outer} {outer} 0 0 1 {at(outer, b)}'
            f'L{at(inner, b)}A{inner} {inner} 0 0 0 {at(inner, a)}Z"/>')


def trefoil(cx, cy, hub, inner, outer):
    blades = "".join(sector(cx, cy, inner, outer, middle) for middle in (-90, 30, 150))
    return f'<circle cx="{cx}" cy="{cy}" r="{hub}"/>{blades}'


def dot(cx, cy, r=4):
    return f'<circle cx="{cx}" cy="{cy}" r="{r}"/>'


def ring(cx, cy, r):
    return f'<circle cx="{cx}" cy="{cy}" r="{r}"/>'


def path(d):
    return f'<path d="{d}"/>'


# name: (strokes, fills)
GLYPHS = {
    "1-player": {
        "hand": (path("M20 36V16M28 32V10M36 32V12M44 34V18M20 36l-8-8M20 36v8a12 12 0 0 0 24 0V32"), ""),
        "fist": (path("M16 26h32v14a14 14 0 0 1-14 14h-4a14 14 0 0 1-14-14zM24 26v10M32 26v10M40 26v10M16 26l6-10h20l6 10"), ""),
        "house": (path("M6 32L32 8l26 24M14 26v30h36V26M26 56V40h12v16"), ""),
        "person": (ring(32, 20, 10) + path("M12 54a20 18 0 0 1 40 0"), ""),
        "smile": (ring(32, 32, 24) + path("M21 38a12 10 0 0 0 22 0"), dot(24, 26, 3.5) + dot(40, 26, 3.5)),
        "channel": (path("M8 12h40v28H26L14 50V40H8zM54 22v30H34M40 46l-6 6 6 6"), ""),
        "microphone": ('<rect x="24" y="6" width="16" height="28" rx="8"/>' + path("M14 28a18 18 0 0 0 36 0M32 46v10M22 56h20"), ""),
        "nearby-voice": (path("M22 42a14 14 0 0 1 0-20M42 42a14 14 0 0 0 0-20M13 50a26 26 0 0 1 0-36M51 50a26 26 0 0 0 0-36"), dot(32, 32, 5)),
        "eye": (path("M6 32Q32 6 58 32Q32 58 6 32Z") + ring(32, 32, 8), ""),
        "head-tracking": (ring(32, 28, 12) + path("M18 56a14 12 0 0 1 28 0M12 20l-6 8 6 8M52 20l6 8-6 8"), ""),
        "recentre": (ring(32, 32, 14) + path("M32 6v12M32 46v12M6 32h12M46 32h12"), ""),
        "recentre-view": (path("M8 20V8h12M44 8h12v12M56 44v12H44M20 56H8V44") + ring(32, 32, 9), ""),
        "screen": ('<rect x="6" y="12" width="52" height="34" rx="4"/>' + path("M22 56h20"), path("M27 21l14 8-14 8z")),
        "headset": (path("M8 20h48v24H42l-10-9-10 9H8z"), ""),
        "wrist-tablet": ('<rect x="16" y="6" width="32" height="52" rx="5"/>' + path("M24 18h16M24 28h16M24 38h9"), dot(32, 50, 3)),
        "backpack": (path("M16 56V24a16 16 0 0 1 32 0v32zM26 8V5h12v3M24 56V38h16v18M16 30h32"), ""),
        "helmet": (HELMET, ""),
        "visor-wipe": (path("M8 46a24 26 0 0 1 48 0zM20 46a12 14 0 0 1 24 0M32 46l12-20"), ""),
        "torch": (path("M6 25h24l10-7v28l-10-7H6zM48 32h10M47 20l9-6M47 44l9 6"), ""),
        "map": (path("M6 14l17-6 18 6 17-6v42l-17 6-18-6-17 6zM23 8v42M41 14v42"), ""),
    },
    "2-ship": {
        "doors": ('<rect x="10" y="8" width="44" height="48" rx="3"/>' + path("M32 8v48"), dot(25, 32, 3) + dot(39, 32, 3)),
        "doors-closed": ('<rect x="10" y="8" width="44" height="48" rx="3"/>' + path("M32 8v48M16 32h10M22 27l5 5-5 5M48 32H38M42 27l-5 5 5 5"), ""),
        "doors-open": (path("M18 8H8v48h10M46 8h10v48H46M28 32H16M21 26l-6 6 6 6M36 32h12M43 26l6 6-6 6"), ""),
        "doors-lock": (DOOR + PADLOCK + path("M35 36v-5a7 7 0 0 1 14 0v5"), dot(42, 45, 2.5)),
        "doors-unlock": (DOOR + PADLOCK + path("M35 36v-9a7 7 0 0 1 13-3"), dot(42, 45, 2.5)),
        "doors-lock-toggle": (DOOR + PADLOCK + path("M35 36v-5a7 7 0 0 1 14 0v5"), path("M38 40h8v10h-8z")),
        "ports-lock": (ring(32, 34, 24) + MINI_LOCK + path("M26 31v-4a6 6 0 0 1 12 0v4"), ""),
        "ports-unlock": (ring(32, 34, 24) + MINI_LOCK + path("M26 31v-8a6 6 0 0 1 11-3"), ""),
        "ports-lock-toggle": (ring(32, 34, 24) + path("M26 31v-4a6 6 0 0 1 12 0v4"), '<rect x="21" y="30" width="22" height="16" rx="2"/>'),
        "launch": (path("M32 6c11 10 13 22 10 36H22C19 28 21 16 32 6zM21 32L10 46h12M43 32l11 14H42M28 50v7M36 50v7"), dot(32, 25, 3.5)),
        "ping": (ring(32, 32, 25) + ring(32, 32, 13) + path("M32 32l17-17"), dot(32, 32, 3.5)),
        "lights-on": (BULB + path("M8 28H4M60 28h-4M13 10l-3-3M51 10l3-3"), ""),
        "lights-off": (BULB + path("M8 10l48 46"), ""),
        "danger": (path("M32 7l27 48H5zM32 24v15"), dot(32, 47, 3)),
        "hail": (path("M32 32v26M23 35a12 12 0 0 1 0-18M41 35a12 12 0 0 0 0-18M15 42a23 23 0 0 1 0-32M49 42a23 23 0 0 0 0-32"), dot(32, 26, 4.5)),
        "dock": (path("M6 16h14v32H6M58 16H44v32h14M26 32h12"), dot(26, 32, 3) + dot(38, 32, 3)),
        "eject": (path("M32 8l22 30H10zM10 52h44"), ""),
        "exit": (path("M36 8H12v48h24M26 32h32M47 21l11 11-11 11"), ""),
        "turret": (path("M8 56h48M16 56V48a16 16 0 0 1 32 0v8M27 33V8M37 33V8"), ""),
        "power": (path("M20 15a22 22 0 1 0 24 0M32 6v24"), ""),
        "shields": (path("M32 6l22 8v16c0 14-10 23-22 28C20 53 10 44 10 30V14z"), ""),
        "thrusters": (path("M22 8h20l8 26H14zM22 43v9M32 43v15M42 43v9"), ""),
        "weapons": (path("M6 22h34v14H6zM40 26h18M40 32h18M14 36l-4 18h12l4-18"), ""),
        "quantum-drive": (ring(32, 32, 25) + ring(32, 32, 9) + path("M32 7v16M32 41v16M7 32h16M41 32h16"), ""),
    },
    "3-flight": {
        "gear": (path("M12 8h40M32 8v28M20 36h24") + ring(20, 48, 8) + ring(44, 48, 8), ""),
        "gear-down": (path("M12 8h40M32 8v18M24 20l8 8 8-8M20 38h24") + ring(20, 50, 7) + ring(44, 50, 7), ""),
        "hover": (path("M10 10h44M32 46V20M21 30l11-11 11 11M16 56h32"), ""),
        "wings-move": (path("M32 8v48M22 14L32 6l10 8M6 32h52M14 22L6 32l8 10M50 22l8 10-8 10"), ""),
        "wings-deploy": (path("M32 8v48M32 24L6 12v14l26 14M32 24l26-12v14L32 40"), ""),
        "control-tower": (path("M32 12V5M18 12h28l-4 16H22zM26 28l-4 29M38 28l4 29M16 57h32"), ""),
        "loading-area": ('<rect x="12" y="32" width="40" height="25" rx="2"/>' + path("M12 42h40M32 5v18M23 15l9 9 9-9"), ""),
        "heads-up": (path("M18 10H6v44h12M46 10h12v44H46M20 32h8M36 32h8M32 20v6"), ""),
        "flight-computer": ('<rect x="16" y="16" width="32" height="32" rx="3"/><rect x="26" y="26" width="12" height="12"/>'
                            + path("M24 16V6M40 16V6M24 58V48M40 58V48M16 24H6M16 40H6M58 24H48M58 40H48"), ""),
        "controls": (ring(32, 32, 25) + ring(32, 32, 7) + path("M25 32H7M39 32h18M32 39v18"), ""),
        "gravity": (path("M32 6v32M21 28l11 11 11-11M8 56h48M18 48h28"), ""),
        "proximity": (ring(32, 32, 12) + '<circle cx="32" cy="32" r="25" stroke-dasharray="13 13"/>', dot(32, 32, 4)),
        "g-meter-reset": (path("M12 44a24 24 0 1 1 40 0M32 32L22 18M20 56h24"), dot(32, 32, 4)),
        "g-limit": (path("M45 18a19 19 0 1 0 5 18H34M54 6v12M54 25v2"), ""),
        "arrow-down": (path("M32 8v46M14 36l18 18 18-18"), ""),
        "arrow-up": (path("M32 56V10M14 28l18-18 18 18"), ""),
        "speed-limit": (path("M12 48a25 25 0 1 1 40 0M32 34l12-12M22 56h20"), dot(32, 34, 4)),
        "cruise": (path("M8 14l16 18L8 50M24 14l16 18-16 18M42 14l16 18-16 18"), ""),
        "stability": (path("M53 22a23 23 0 1 0 2 14M55 10v13H42"), '<rect x="23" y="30" width="18" height="14" rx="2"/>'
                      + path("M25 30v-3a7 7 0 0 1 14 0v3h-4v-3a3 3 0 0 0-6 0v3z")),
        "target-assist": (ring(40, 24, 17) + path("M6 58q2-18 20-22M40 14v4M40 30v4M30 24h4M46 24h4"), dot(40, 24, 2.5)),
        "decouple": (path("M26 20h-6a12 12 0 0 0 0 24h6M38 20h6a12 12 0 0 1 0 24h-6M32 6v10M32 48v10"), ""),
        "wind": (path("M6 24h30a8 8 0 1 0-8-8M6 36h44a8 8 0 1 1-8 8M6 48h20"), ""),
        "compass": (ring(32, 32, 25) + path("M43 21l-7 15-15 7 7-15z"), ""),
        "chevrons": (path("M10 34l22-20 22 20M10 52l22-20 22 20"), ""),
        "paper-plane": (path("M32 6l22 50-22-13-22 13zM32 18v25"), ""),
        "streaks": (path("M6 18h18M6 32h26M6 46h18M36 12l20 20-20 20"), ""),
    },
    "4-modes": {
        "missile": (path("M50 6c-14 2-22 8-28 18l12 12C44 30 50 20 52 8zM22 24l-12 4 6 6M34 36l-4 12-6-6M18 40L8 50M24 46L14 56"), dot(39, 19, 3)),
        "gunsight": (ring(32, 32, 19) + path("M32 4v16M32 44v16M4 32h16M44 32h16"), dot(32, 32, 3.5)),
        "pickaxe": (path("M10 56l30-32M16 12c18-4 36 10 38 34M36 14l10 10"), ""),
        "fuel": (path("M32 6c12 15 18 24 18 33a18 18 0 0 1-36 0C14 30 20 21 32 6zM24 40a8 8 0 0 0 8 8"), ""),
        "claw": (path("M32 5v12M12 40c0-14 8-23 20-23s20 9 20 23M12 40l9 16M52 40l-9 16M32 17v25"), ""),
        "scan-cone": (path("M32 56L9 16a46 46 0 0 1 46 0zM20 35a24 24 0 0 1 24 0"), ""),
        "scan-frame": (path("M8 20V8h12M44 8h12v12M56 44v12H44M20 56H8V44M8 32h48"), ""),
        "laser": (path("M6 32h32M46 22l10-10M48 32h11M46 42l10 10"), dot(40, 32, 4)),
        "beam-narrow": (path("M25 10h14M32 56l-7-46M32 56l7-46M6 10h8M11 5l5 5-5 5M58 10h-8M53 5l-5 5 5 5"), ""),
        "beam-wide": (path("M8 10h48L32 56zM22 24h20"), ""),
        "cargo-drop": (path("M32 5l22 12v24L32 53 10 41V17zM10 17l22 12 22-12M32 29v24"), ""),
        "canister-1": (CANISTER + path("M26 46h12"), ""),
        "canister-2": (CANISTER + path("M26 46h12M26 37h12"), ""),
        "canister-3": (CANISTER + path("M26 46h12M26 37h12M26 28h12"), ""),
        "sliders": (path("M14 8v48M32 8v48M50 8v48"), '<rect x="7" y="34" width="14" height="9" rx="2"/>'
                    '<rect x="25" y="16" width="14" height="9" rx="2"/><rect x="43" y="28" width="14" height="9" rx="2"/>'),
        "previous": (ring(32, 32, 25) + path("M37 20L25 32l12 12"), ""),
        "next": (ring(32, 32, 25) + path("M27 20l12 12-12 12"), ""),
        "cycle-left": (path("M12 24a22 22 0 1 1-1 14M10 10v15h15"), ""),
        "cycle-right": (path("M52 24a22 22 0 1 0 1 14M54 10v15H39"), ""),
        "cycle-structure": (path("M12 24a22 22 0 1 1-1 14M10 10v15h15"), '<rect x="25" y="26" width="14" height="14"/>'),
        "centre": (path("M32 5v16M25 15l7 7 7-7M32 59V43M25 49l7-7 7 7M5 32h16M15 25l7 7-7 7M59 32H43M49 25l-7 7 7 7"), ""),
        "spacing-less": (path("M32 8v48M6 32h16M15 24l8 8-8 8M58 32H42M49 24l-8 8 8 8"), ""),
        "spacing-more": (path("M32 8v48M22 32H6M14 24l-8 8 8 8M42 32h16M50 24l8 8-8 8"), ""),
        "swap-axis": (path("M8 44V10M8 10l-4 6M8 10l4 6M20 56h34M54 56l-6-4M54 56l-6 4M22 42a22 22 0 0 1 18-20M40 22l-8-3M40 22l-5 7"), ""),
        "gimbal": (ring(32, 32, 25) + '<ellipse cx="32" cy="32" rx="25" ry="9"/><ellipse cx="32" cy="32" rx="9" ry="25"/>', ""),
        "pull": (path("M32 4v26M21 20l11 11 11-11M8 40a24 18 0 0 0 48 0"), ""),
        "push": (path("M32 32V6M21 16L32 5l11 11M8 40a24 18 0 0 0 48 0"), ""),
    },
    "5-weapons": {
        "aim-combine": (path("M6 10l22 17M6 54l22-17M42 32h16") + ring(34, 32, 8), ""),
        "aim-fade": ('<circle cx="32" cy="32" r="24" stroke-dasharray="4 11"/>' + ring(32, 32, 11), dot(32, 32, 3)),
        "aim-line": (path("M6 58l32-32") + ring(46, 18, 11), dot(46, 18, 3)),
        "lead-lag": (ring(14, 32, 9) + ring(50, 32, 9) + path("M23 32h18M35 26l6 6-6 6"), ""),
        "stagger": (path("M6 16h28M30 32h28M6 48h28M28 10l6 6-6 6M52 26l6 6-6 6M28 42l6 6-6 6"), ""),
        "zoom": (ring(26, 26, 19) + path("M40 40l17 17M26 18v16M18 26h16"), ""),
    },
    "6-hazard": {
        "radiation": ("", trefoil(32, 33, 5.5, 9.5, 27)),
        "radiation-ring": (ring(32, 32, 28), trefoil(32, 32, 4, 7, 20)),
        "radiation-sign": (path("M32 5l28 50H4z"), trefoil(32, 39, 2.8, 5, 13)),
        "radiation-damage": (path("M32 4l7 12 13-4-3 13 11 7-11 7 3 13-13-4-7 12-7-12-13 4 3-13L4 32l11-7-3-13 13 4z"), trefoil(32, 32, 2.6, 4.6, 12)),
        "radiation-person": (ring(32, 14, 9) + path("M10 58V46a14 14 0 0 1 14-14h16a14 14 0 0 1 14 14v12"), trefoil(32, 48, 2.2, 4, 11)),
        "radiation-danger": (path("M14 40V28a18 20 0 0 1 36 0v12l-8 4v12H22V44zM32 44v12"), dot(25, 30, 5) + dot(39, 30, 5)),
    },
    "9-controls": {
        "button": ('<rect x="8" y="8" width="48" height="48" rx="12"/><rect x="20" y="20" width="24" height="24" rx="6"/>', dot(32, 32, 4)),
        "switch": ('<rect x="5" y="18" width="54" height="28" rx="14"/>', dot(44, 32, 8)),
        "dial-gauge": (path("M10 50a26 26 0 1 1 44 0M32 36l11-15M14 34h5M45 34h5"), dot(32, 36, 5)),
        "horizon": (ring(32, 32, 25) + path("M8 38l16-6h16l16 6M24 22h16M28 14h8"), ""),
        "flag": (path("M14 58V8M14 10c12-6 22 6 36 0v24c-14 6-24-6-36 0"), ""),
        "pages": ('<rect x="6" y="18" width="36" height="38" rx="4"/>' + path("M16 8h38a4 4 0 0 1 4 4v34M18 37h12M26 31l6 6-6 6"), ""),
        "lamp": ('<rect x="6" y="18" width="52" height="28" rx="5"/>' + path("M16 28h32M16 36h20M18 10v-3M32 10V6M46 10V7"), ""),
    },
    "7-place": {
        "pin": (path("M32 59C18 42 12 34 12 25a20 20 0 0 1 40 0c0 9-6 17-20 34z") + ring(32, 25, 7), ""),
    },
}


def document(strokes, fills, view="0 0 64 64"):
    body = ""
    if strokes:
        body += ('<g fill="none" stroke="#ffffff" stroke-width="4" stroke-linecap="round" '
                 f'stroke-linejoin="round">{strokes}</g>')
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{view}">{body}{fills}</svg>\n'


def write(relative, text):
    out = ROOT / relative
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(text, encoding="utf-8", newline="\n")


for group, glyphs in GLYPHS.items():
    for name, (strokes, fills) in glyphs.items():
        write(f"icons/{group}/{name}.svg", document(strokes, fills))

# The ship seen from above. The plugin reads `points` to fill or outline it.
write("icons/2-ship/ship.svg",
      '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><polygon points="'
      "32,5 36,18 38,28 57,42 57,48 39,44 37,52 43,57 43,59 21,59 21,57 27,52 25,44 7,48 7,42 26,28 28,18"
      '"/></svg>\n')

# The CrimeStat badge: a six-sided plate, side ticks, and a disc the plugin prints the level in.
write("icons/7-place/crimestat.svg",
      '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">'
      '<path fill="#FFFFFF" d="M32 3l25 14.5v29L32 61 7 46.500v-29zM32 9.500L12.700 20.700v22.600L32 54.500l19.300-11.200V20.700z"'
      ' fill-rule="evenodd"/>'
      '<path fill="#FFFFFF" d="M1 24h3v16H1zM60 24h3v16h-3z"/>'
      '<circle fill="#FFFFFF" cx="32" cy="32" r="15.400"/></svg>\n')

# Maker marks are plain letter codes in block strokes, not the makers' logos.
LETTERS = {
    "A": "04 01 10 20 31 34|02 32", "B": "00 04 24 33 22 02|22 31 20 00", "C": "30 00 04 34",
    "D": "00 04 24 33 31 20 00", "E": "30 00 04 34|02 22", "G": "30 00 04 34 32 22",
    "I": "00 30|04 34|10 14", "K": "00 04|30 02 34", "L": "00 04 34", "M": "04 00 12 30 34",
    "N": "04 00 34 30", "O": "00 30 34 04 00", "P": "04 00 30 32 02", "R": "04 00 30 32 02|12 34",
    "S": "30 00 02 32 34 04", "T": "00 30|10 14", "U": "00 04 34 30", "V": "00 14 30", "X": "00 34|30 04",
}
CODES = ["AEGS", "ANVL", "XNAA", "ARGO", "BANU", "CNOU", "CRUS", "DRAK", "ESPR", "GAMA", "GRIN",
         "KRIG", "MRAI", "MISC", "ORIG", "RSI", "TMBL"]


def bar(a, b, half=2.2):
    """A line segment as a filled quad with square ends."""
    (ax, ay), (bx, by) = a, b
    length = math.hypot(bx - ax, by - ay)
    ux, uy = (bx - ax) / length * half, (by - ay) / length * half
    corners = [(ax - ux - uy, ay - uy + ux), (ax - ux + uy, ay - uy - ux),
               (bx + ux + uy, by + uy - ux), (bx + ux - uy, by + uy + ux)]
    return "M" + "L".join(f"{x:.2f} {y:.2f}" for x, y in corners) + "Z"


for code in CODES:
    shapes, left = "", 4.0
    for letter in code:
        for stroke in LETTERS[letter].split("|"):
            points = [(left + int(p[0]) * 5.5, 4 + int(p[1]) * 6.0) for p in stroke.split()]
            shapes += "".join(bar(a, b) for a, b in zip(points, points[1:]))
        left += 24.0
    width = left - 24.0 + 16.5 + 4.0
    write(f"icons/8-makers/{code.lower()}.svg",
          f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width:.1f} 32">'
          f'<path fill="#C8D6E5" d="{shapes}"/></svg>\n')

# The plugin's own badge: a docking clamp around a key.
write("brand/emblem.svg",
      '<svg xmlns="http://www.w3.org/2000/svg" viewBox="-84 -84 168 168"><g fill="none" stroke="currentColor" '
      'stroke-width="10" stroke-linecap="round" stroke-linejoin="round">'
      '<path d="M-30 -62H-46L-62 -46V46L-46 62H-30M30 -62H46L62 -46V46L46 62H30"/>'
      '<rect x="-30" y="-30" width="60" height="60" rx="12"/></g>'
      '<path fill="currentColor" d="M0 -18L16 14L0 6L-16 14Z"/></svg>\n')

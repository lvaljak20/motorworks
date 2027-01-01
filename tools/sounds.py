"""Makes the workshop's sounds from nothing. The engines are made in the game (src/engine.rs).

Needs numpy, scipy and imageio-ffmpeg."""

import subprocess
from pathlib import Path

import numpy as np
from scipy.signal import butter, sosfilt

RATE = 44100
FOLDER = Path(__file__).resolve().parent.parent / "assets/motorworks/sounds"


def seconds(n):
    return np.arange(int(n * RATE)) / RATE


def noise(n, low, high, seed):
    x = np.random.default_rng(seed).standard_normal(int(n * RATE))
    return sosfilt(butter(2, (low, high), "bandpass", fs=RATE, output="sos"), x)


def clink(n, tones, fall, seed, click=0.6):
    """Metal that is struck: tones that do not fit together, and a click."""
    t = seconds(n)
    x = sum(a * np.sin(2 * np.pi * f * t + i) * np.exp(-t * fall * (0.7 + i * 0.35)) for i, (f, a) in enumerate(tones))
    return x + click * noise(n, 1500, 9000, seed) * np.exp(-t * 160)


def thud(n, f, seed):
    t = seconds(n)
    return np.sin(2 * np.pi * np.cumsum(f * (1 + 1.2 * np.exp(-t * 60))) / RATE) * np.exp(-t * 22) + 0.5 * noise(n, 120, 900, seed) * np.exp(-t * 45)


def put(long, *pieces):
    out = np.zeros(int(long * RATE))
    for at, loud, x in pieces:
        i = int(at * RATE)
        x = x[: len(out) - i]
        out[i : i + len(x)] += loud * x
    return out


STEEL = [(1870, 0.5), (2930, 0.35), (4310, 0.25), (6120, 0.12)]
SMALL = [(3150, 0.4), (4870, 0.3), (7230, 0.2)]


def ratchet(clicks, gap, seed):
    ticks = [(0.02 + i * gap * (1 + 0.08 * np.sin(i * 2.1)), 0.5 + 0.12 * (i % 3), clink(0.05, SMALL, 95, seed + i, 1.1)) for i in range(clicks)]
    return ticks, 0.02 + clicks * gap


def bolt(seed):
    """A part drops into place, and a ratchet makes it fast."""
    ticks, end = ratchet(9, 0.034, seed)
    return put(0.75, (0, 0.9, thud(0.25, 95, seed)), (0.005, 0.45, clink(0.3, STEEL, 26, seed)),
               *[(at + 0.13, loud, x) for at, loud, x in ticks], (end + 0.13, 0.5, clink(0.14, STEEL, 45, seed + 40)))


def unbolt(seed):
    ticks, end = ratchet(7, 0.03, seed)
    return put(0.65, *ticks, (end + 0.02, 0.8, clink(0.35, STEEL, 20, seed + 50)), (end + 0.03, 0.4, thud(0.2, 130, seed)))


def hydraulic(up):
    """The lift: a pump that whines, oil that hisses, and a stop."""
    n = 1.1
    t = seconds(n)
    f = np.linspace(150, 205, len(t)) if up else np.linspace(170, 105, len(t))
    turn = 2 * np.pi * np.cumsum(f) / RATE
    hum = sum(np.sin(turn * k) / k for k in (1, 2, 3, 5)) * (1 + 0.25 * np.sin(2 * np.pi * 24 * t))
    env = np.clip(t / 0.06, 0, 1) * np.clip((0.95 - t) / 0.12, 0, 1)
    x = (0.35 * hum + (0.35 if up else 0.8) * noise(n, 1800, 6500, 5)) * env
    return put(1.3, (0, 1, x), (0.93, 0.9, thud(0.3, 70, 9)), (0.94, 0.4, clink(0.3, STEEL, 24, 8)))


def door():
    return put(0.4, (0, 1, thud(0.3, 85, 21)), (0.012, 0.35, clink(0.2, STEEL, 40, 22)), (0.06, 0.3, clink(0.1, SMALL, 70, 23)))


def horn():
    """Two squeezes of a rubber bulb: a reed that buzzes in a brass trumpet."""
    def honk(n):
        t = seconds(n)
        f = 236 * (1 + 0.05 * np.minimum(t / 0.04, 1) - 0.09 * np.maximum(t - n * 0.6, 0) / n)
        turn = np.cumsum(f) / RATE
        x = np.tanh(2.6 * np.sin(2 * np.pi * turn) + 1.3 * np.sin(4 * np.pi * turn + 0.6) + 0.7 * np.sin(6 * np.pi * turn))
        x = sosfilt(butter(2, (320, 2600), "bandpass", fs=RATE, output="sos"), x) + 0.05 * noise(n, 600, 5000, 5)
        return x * np.minimum(t / 0.018, 1) * np.clip((n - t) / 0.07, 0, 1)

    return put(0.62, (0.0, 0.8, honk(0.16)), (0.23, 1.0, honk(0.36)))


def fire():
    """A crack, a deep thump that rolls away, and the case that falls on the floor."""
    t = seconds(2.2)
    crack = noise(2.2, 900, 9000, 31) * np.exp(-t * 42)
    thump = np.sin(2 * np.pi * np.cumsum(34 + 95 * np.exp(-t * 26)) / RATE) * np.exp(-t * 5.5)
    roar = noise(2.2, 40, 520, 32) * np.exp(-t * 6.5)
    echo = noise(2.2, 60, 340, 33) * np.clip(t / 0.18, 0, 1) * np.exp(-t * 2.6)
    boom = np.tanh(1.9 * (1.1 * crack + 1.5 * thump + 2.6 * roar)) + 0.9 * echo
    return put(2.2, (0, 1, boom), (1.15, 0.10, clink(0.5, [(1240, 0.5), (2210, 0.4), (3480, 0.3)], 9, 34, 0.3)), (1.32, 0.05, clink(0.4, [(1310, 0.5), (2350, 0.4)], 12, 35, 0.2)))


def bounce():
    """Steel that rings, and a shot that whirrs off."""
    t = seconds(1.1)
    f = 2300 * np.exp(-t * 1.5) * (1 + 0.03 * np.sin(2 * np.pi * 31 * t))
    whirr = np.sin(2 * np.pi * np.cumsum(f) / RATE) * np.clip(t / 0.03, 0, 1) * np.exp(-t * 4.5) * (0.6 + 0.4 * np.sin(2 * np.pi * 31 * t))
    ring = clink(1.1, [(410, 0.7), (930, 0.6), (1710, 0.4), (2890, 0.25)], 8, 41, 1.2)
    return put(1.1, (0, 1.0, ring), (0.02, 0.35, whirr))


def mg():
    t = seconds(0.32)
    crack = noise(0.32, 700, 8500, 51) * np.exp(-t * 75)
    body = np.sin(2 * np.pi * np.cumsum(90 + 140 * np.exp(-t * 60)) / RATE) * np.exp(-t * 34)
    tail = noise(0.32, 150, 1400, 52) * np.exp(-t * 17)
    return np.tanh(1.7 * (1.6 * crack + 0.9 * body + 0.8 * tail))


def cannon():
    """Shorter than the gun of a tank and deeper than a machine gun."""
    t = seconds(0.6)
    crack = noise(0.6, 500, 7000, 61) * np.exp(-t * 55)
    body = np.sin(2 * np.pi * np.cumsum(58 + 120 * np.exp(-t * 45)) / RATE) * np.exp(-t * 16)
    tail = noise(0.6, 80, 800, 62) * np.exp(-t * 9)
    return np.tanh(1.8 * (1.2 * crack + 1.4 * body + 1.1 * tail))


SOUNDS = {
    "gun/cannon": (cannon, 0.85),
    "lift/bolt_1": (lambda: bolt(1), 0.7), "lift/bolt_2": (lambda: bolt(101), 0.7), "lift/unbolt": (lambda: unbolt(7), 0.65),
    "lift/raise": (lambda: hydraulic(True), 0.6), "lift/lower": (lambda: hydraulic(False), 0.6), "car/door": (door, 0.8),
    "car/horn": (horn, 0.75),
    "gun/fire": (fire, 0.95), "gun/bounce": (bounce, 0.7), "gun/mg": (mg, 0.75),
}


def main():
    import imageio_ffmpeg

    for name, (make, peak) in SOUNDS.items():
        x = make()
        x[-400:] *= np.linspace(1, 0, 400)
        x = x / np.abs(x).max() * peak
        path = FOLDER / f"{name}.ogg"
        path.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(
            [imageio_ffmpeg.get_ffmpeg_exe(), "-y", "-v", "error", "-f", "s16le", "-ar", str(RATE), "-ac", "1", "-i", "-",
             "-c:a", "libvorbis", "-q:a", "5", "-serial_offset", "1", "-fflags", "+bitexact", "-flags:a", "+bitexact", str(path)],
            input=(x * 32767).astype("<i2").tobytes(), check=True)


if __name__ == "__main__":
    main()

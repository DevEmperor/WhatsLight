#!/usr/bin/env python3
"""Makes the sounds of WhatsLight: sounds/*.wav, every tone is calculated here."""

import math
import struct
import wave
from pathlib import Path

RATE = 44100
FOLDER = Path(__file__).resolve().parent.parent / "sounds"


def tone(samples, start, length, frequency, level, attack=0.004, decay=5.0, overtones=((1, 1.0), (2, 0.28), (3, 0.09))):
    """A soft bell: a few overtones that fade, the higher ones faster"""
    first = int(start * RATE)
    count = int(length * RATE)
    if len(samples) < first + count:
        samples.extend([0.0] * (first + count - len(samples)))
    for i in range(count):
        t = i / RATE
        rise = min(1.0, t / attack)
        end = min(1.0, (length - t) / 0.02)
        value = sum(part * math.exp(-decay * number * 0.8 * t) * math.sin(2 * math.pi * frequency * number * t) for number, part in overtones)
        samples[first + i] += value * level * rise * end


def save(name, samples, length=None):
    if length:
        samples = (samples + [0.0] * int(length * RATE))[: int(length * RATE)]
    loudest = max(1.0, max(abs(value) for value in samples) / 0.89)
    FOLDER.mkdir(exist_ok=True)
    with wave.open(str(FOLDER / f"{name}.wav"), "wb") as file:
        file.setnchannels(1)
        file.setsampwidth(2)
        file.setframerate(RATE)
        file.writeframes(b"".join(struct.pack("<h", int(value / loudest * 32767)) for value in samples))


def message():
    # Two rising notes, close together
    samples = []
    tone(samples, 0.0, 0.34, 783.99, 0.42, decay=9)
    tone(samples, 0.085, 0.42, 1174.66, 0.46, decay=8)
    save("message", samples)


def tones():
    # The other sounds a chat can have
    wood = ((1, 1.0), (4, 0.22), (10, 0.05))
    glass = ((1, 1.0), (2.76, 0.4), (5.4, 0.16))
    choices = {
        "chime": ([(0.0, 1046.5), (0.12, 1318.51), (0.24, 1567.98)], dict(decay=6)),
        "marimba": ([(0.0, 523.25), (0.11, 659.26), (0.22, 783.99), (0.33, 1046.5)], dict(decay=11, overtones=wood)),
        "glass": ([(0.0, 1244.51)], dict(decay=3.4, overtones=glass)),
        "knock": ([(0.0, 220.0), (0.13, 220.0)], dict(decay=26, overtones=wood)),
        "bell": ([(0.0, 659.26), (0.16, 523.25)], dict(decay=3.2)),
        "pebble": ([(0.0, 880.0), (0.07, 698.46), (0.14, 1046.5)], dict(decay=20)),
    }
    for name, (notes, how) in choices.items():
        samples = []
        for start, frequency in notes:
            tone(samples, start, 0.6, frequency, 0.42, **how)
        save(f"tone-{name}", samples)


def sent():
    # A drop: one short note that slides up
    samples = []
    phase = 0.0
    count = int(0.11 * RATE)
    for i in range(count):
        t = i / RATE
        phase += 2 * math.pi * (520 + 520 * (t / 0.11) ** 1.6) / RATE
        samples.append(0.34 * math.sin(phase) * min(1.0, t / 0.004) * math.exp(-26 * t))
    save("sent", samples)


def ringtone():
    # A calm phrase in D major that repeats after four seconds
    samples = []
    melody = [(0.0, 587.33), (0.2, 739.99), (0.4, 880.0), (0.6, 1174.66), (1.0, 987.77), (1.2, 880.0), (1.6, 739.99), (1.8, 880.0)]
    for start, frequency in melody:
        tone(samples, start, 0.9, frequency, 0.34, decay=4.2)
    for start, frequency in ((0.0, 293.66), (1.0, 246.94), (1.6, 220.0)):
        tone(samples, start, 1.2, frequency, 0.22, decay=2.6)
    save("ringtone", samples, 4.0)


def ringback():
    # What the caller hears until somebody answers
    samples = []
    count = int(1.0 * RATE)
    for i in range(count):
        t = i / RATE
        edge = min(1.0, t / 0.03, (1.0 - t) / 0.05)
        samples.append(0.16 * edge * (math.sin(2 * math.pi * 392.0 * t) + 0.5 * math.sin(2 * math.pi * 493.88 * t)))
    save("ringback", samples, 4.0)


message()
tones()
sent()
ringtone()
ringback()

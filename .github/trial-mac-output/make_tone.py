import math
import struct
import sys
import wave

path = sys.argv[1]
rate = 48000
seconds = 180
frequency = 330.0
amplitude = 1000
with wave.open(path, "w") as file:
    file.setnchannels(1)
    file.setsampwidth(2)
    file.setframerate(rate)
    frames = bytearray()
    for index in range(rate * seconds):
        sample = int(amplitude * math.sin(2 * math.pi * frequency * index / rate))
        frames += struct.pack("<h", sample)
    file.writeframes(bytes(frames))
print("wrote", path)

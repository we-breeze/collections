"""Emit CPython hashes and set iteration order for shared UTF-8 test inputs."""

import sys

assert sys.implementation.name == "cpython" and sys.hash_info.width == 64
assert sys.version_info >= (3, 12) and sys.hash_info.algorithm == "siphash13"
values = sys.stdin.read().split("\n")
positions = {value: index for index, value in enumerate(values)}
pairs = [(value, values[(index * 17 + 9) % len(values)]) for index, value in enumerate(values)]


def emit(items):
    print(" ".join(map(str, items)))


emit(map(hash, values))
emit(map(hash, pairs))
strings = set(values)
emit(positions[value] for value in strings)
for value in values[::5]:
    strings.remove(value)
for value in values[::11]:
    strings.add(value)
emit(positions[value] for value in strings)
emit(positions[value] for value in strings - set(values[::7]))

rows = set(pairs)
emit(positions[first] for first, _ in rows)
emit(positions[value] for value in {first for first, _ in rows})
emit(positions[value] for value in {second for _, second in rows})

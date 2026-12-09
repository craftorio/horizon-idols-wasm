"""Writes a structure template (.nbt): gzip, big-endian NBT, the same bytes each time. Compounds are dicts, lists are
lists of one type, numbers are ints.
"""
import gzip
import struct


def kind(value):
    return {int: 3, str: 8, list: 9, dict: 10}[type(value)]


def payload(value):
    if isinstance(value, int):
        return struct.pack(">i", value)
    if isinstance(value, str):
        raw = value.encode()
        return struct.pack(">H", len(raw)) + raw
    if isinstance(value, list):
        head = struct.pack(">bi", kind(value[0]) if value else 0, len(value))
        return head + b"".join(payload(v) for v in value)
    return b"".join(struct.pack(">b", kind(v)) + payload(k) + payload(v) for k, v in value.items()) + b"\0"


def file(root):
    # level 0 stores the bytes as they are: no zlib version changes them
    return gzip.compress(struct.pack(">b", 10) + payload("") + payload(root), 0, mtime=0)


def template(blocks, data_version=5023):
    """blocks: {(x, y, z): (state, nbt or None)}, a state is "id" or "id[key=value,...]" without `minecraft:`."""
    palette, places = [], []
    for pos, (state, data) in sorted(blocks.items()):
        if state not in palette:
            palette.append(state)
        places.append({"pos": list(pos), "state": palette.index(state), **({"nbt": data} if data else {})})
    size = [max(p[i] for p in blocks) + 1 for i in range(3)]
    return file({"size": size, "entities": [], "blocks": places, "palette": [entry(s) for s in palette],
                 "DataVersion": data_version})


def entry(state):
    """A state as data files write it: {"id", "properties"}."""
    name, _, rest = state.partition("[")
    out = {"id": name if ":" in name else f"minecraft:{name}"}
    if rest:
        out["properties"] = dict(pair.split("=") for pair in rest[:-1].split(","))
    return out

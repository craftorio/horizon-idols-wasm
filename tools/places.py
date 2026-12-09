"""The names of places that new idols get, from assets/craftorio_idols/names/: a file for each kind of place, with rows of an
id and the name in English, Russian and Ukrainian. Never remove an id or use it again: saved worlds have it. The same goes
for the parts of made names (name_parts.json), which follow when a list is in use: nouns with their gender in Russian and in
Ukrainian, adjectives with their forms (m, f, n, plural), and owners in the genitive.
"""
import glob
import json
import os
import sys

M = "craftorio_idols"
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def lists():
    """{kind of place: its rows}"""
    out = {}
    for path in sorted(glob.glob(os.path.join(ROOT, "assets", M, "names", "*.json"))):
        with open(path, encoding="utf-8") as f:
            out[os.path.basename(path)[:-5]] = json.load(f)
    return out


TEXT = {f"{M}.place.{row[0]}": tuple(row[1:]) for rows in lists().values() for row in rows}
# a name that is there already, and its number
TEXT[f"{M}.name.again"] = ("%s %s", "%s %s", "%s %s")

TEXT[f"{M}.name.adjective"] = ("%s %s", "%s %s", "%s %s")
TEXT[f"{M}.name.owner"] = ("%s of %s", "%s %s", "%s %s")


def part_texts():
    """The texts of the parts. An adjective has one for each pair of genders that its nouns have."""
    with open(os.path.join(ROOT, "assets", M, "name_parts.json"), encoding="utf-8") as f:
        kinds = json.load(f)
    out = {}
    for kind, parts in kinds.items():
        key = f"{M}.place.part.{kind}."
        for noun, en, ru, _, uk, _ in parts["nouns"]:
            out[key + noun] = (en, ru, uk)
        for owner, *texts in parts["owners"]:
            out[key + owner] = tuple(texts)
        for adjective, en, ru, uk in parts["adjectives"]:
            for a, b in sorted({(noun[3], noun[5]) for noun in parts["nouns"]}):
                out[f"{key}{adjective}.{a}{b}"] = (en, ru["mfnp".index(a)], uk["mfnp".index(b)])
    return out


TEXT.update(part_texts())

if __name__ == "__main__":  # the names as a table, for a person to read
    print("| Place | English | Russian | Ukrainian |\n|---|---|---|---|")
    for kind, rows in lists().items():
        for _, *names in rows:
            sys.stdout.write(f"| {kind} | {' | '.join(names)} |\n")

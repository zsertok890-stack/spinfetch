"""Pack the generated SDFs by glyph name, independently of model order."""
import re
import zlib
from pathlib import Path

root = Path(__file__).resolve().parents[1]
src = (root / "src/logos.rs").read_text()
names = sorted(set(re.findall(r'"((?:linux|rare)-[a-z_]+)"', src)))
assert names
archive = bytearray()
for name in names:
    field = (root / "target/fields" / (name + ".sdf")).read_bytes()
    assert len(field) == 128 * 128
    # Adjacent distances usually differ by only a few units.
    delta = bytes((x - y) % 256 for x, y in zip(field, b"\0" + field))
    data = zlib.compress(delta, 9)
    archive += name.encode("ascii") + b"\0" + len(data).to_bytes(2, "little") + data
(root / "assets/icons.pack").write_bytes(archive)

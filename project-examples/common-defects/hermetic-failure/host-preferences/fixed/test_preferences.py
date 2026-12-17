from pathlib import Path
from tempfile import TemporaryDirectory

from preferences import theme

with TemporaryDirectory() as directory:
    fixture = Path(directory)
    (fixture / "theme").write_text("light")
    print(theme(fixture))

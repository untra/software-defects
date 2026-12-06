from pathlib import Path


def theme():
    return (Path.home() / "theme").read_text()


def test_theme_reads_the_home_it_owns(monkeypatch, tmp_path):
    monkeypatch.setenv("HOME", str(tmp_path))
    (tmp_path / "theme").write_text("light")
    assert theme() == "light"

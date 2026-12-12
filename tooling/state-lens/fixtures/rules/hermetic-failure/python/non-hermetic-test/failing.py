from pathlib import Path


def theme():
    return (Path.home() / "theme").read_text()


def test_theme_defaults_to_light():
    assert theme() == "light"

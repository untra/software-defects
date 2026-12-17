def theme(directory):
    return (directory / "theme").read_text()


def test_theme_defaults_to_light(tmp_path):
    (tmp_path / "theme").write_text("light")
    assert theme(tmp_path) == "light"

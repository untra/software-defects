# SMELL: unpinned requirements drift on every install
requests
flask

# RIGHT: pin exact versions (and hashes), then scan them
requests==2.32.3   # produced by pip-compile (pip-tools)
flask==3.0.3
# CI: `pip-audit` flags pinned versions with known CVEs
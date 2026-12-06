# SMELL: read a config key directly, assuming the deploy still provides it.
# (impure functions x library/version mismanagement)
TIMEOUT = os.environ["RPC_TIMEOUT_MS"]   # renamed to RPC_TIMEOUT_S in v2 -> KeyError
def call():
    client.invoke(timeout=int(TIMEOUT))

# RIGHT: read through validated config -- presence check + migration-aware error.
def get_timeout():
    raw = os.environ.get("RPC_TIMEOUT_S")
    if raw is None:
        raise ConfigError("RPC_TIMEOUT_S required (was RPC_TIMEOUT_MS before v2)")
    return float(raw)
import pickle

# DANGER: pickle reconstructs arbitrary objects -- and runs __reduce__
data = pickle.loads(untrusted_bytes)   # attacker payload = RCE

# An attacker's class can do this on load:
class Exploit:
    def __reduce__(self):
        return (os.system, ("rm -rf /",))   # runs during loads()

# RIGHT: a data-only format + an explicit schema
import json
from pydantic import BaseModel
class Order(BaseModel): id: int; qty: int
order = Order(**json.loads(untrusted_bytes))   # validated, no code
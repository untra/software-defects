# SMELL: deserialize bytes that crossed a trust boundary.
# (file-network-access x insecure-deserialization)
data = pickle.loads(sock.recv(4096))   # attacker-controlled bytes ->
                                       # arbitrary objects / code on load

# RIGHT: use a data-only format and validate the result.
data = json.loads(sock.recv(4096))     # no code execution on parse
record = Record(**validate(data))      # then check the shape
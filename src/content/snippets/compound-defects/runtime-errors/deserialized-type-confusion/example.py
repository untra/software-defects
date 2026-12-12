# SMELL: trust the deserialized shape, then mutate it as the assumed type.
# (insecure deserialization x this-mutation)
data = json.loads(body)          # could be a list, str, number -- anything
data["seen"] = True              # assumes a dict; TypeError on a list/str
return save(data)

# RIGHT: parse into a known type at the boundary; reject the rest.
raw = json.loads(body)
if not isinstance(raw, dict):
    raise BadRequest("object expected")
record = Record(**raw)           # validated shape; safe to mutate
record.seen = True
return save(record)
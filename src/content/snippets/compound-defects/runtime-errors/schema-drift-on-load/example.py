# SMELL: a mixin rehydrates rows by setting every key from the payload.
# (macro & mixin misuse x insecure deserialization)
class FromDict:                         # shared across all models
    @classmethod
    def load(cls, d):
        o = cls.__new__(cls)
        o.__dict__.update(d)            # sets WHATEVER keys the old schema had
        return o
# v1 stored {"addr": ...}; v2 renamed it "address" -> o.address is missing
# and a stale "addr" rides along. Later o.address -> AttributeError.

# RIGHT: map through a versioned, allow-listed schema on load.
class FromDict:
    @classmethod
    def load(cls, d):
        d = migrate(d, d.get("_v", 1))  # bring the old shape to current
        return cls(**{k: d[k] for k in cls.FIELDS})   # only known fields
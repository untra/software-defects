# SMELL: two deployed versions share one store, no schema contract.
# (file/network access x unconstrained inputs)
# during a rolling deploy:
record["amount"] = 1050      # v1 writes cents (int)
record["amount"] = 10.50     # v2 writes dollars (float) -- same field
# readers can no longer tell which; the ledger is now corrupt.

# RIGHT: version the payload and validate on read.
record = {"schema": 2, "amount_cents": 1050}
assert record["schema"] == READER_SCHEMA   # refuse mixed-version data
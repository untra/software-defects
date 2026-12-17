# SMELL: read fixed-size chunks from a stream with no framing contract.
# (async I/O misuse x unconstrained inputs)
async def read_msg(reader):
    return await reader.read(1024)     # message length is unknown / unbounded
# a 1500-byte message splits across two reads; a 300-byte one merges with the
# next. Records run together and get persisted mis-framed -- corrupt at rest.

# RIGHT: frame the stream; read exactly the declared length.
async def read_msg(reader):
    header = await reader.readexactly(4)
    n = int.from_bytes(header, "big")
    if n > MAX_MSG:
        raise ValueError("frame too large")
    return await reader.readexactly(n)   # exact message boundary, bounded
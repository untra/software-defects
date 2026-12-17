def f():
    buf = bytearray(b'abc')
    other = bytearray(b'xyz')
    with memoryview(buf) as mv:
        _ = mv[0]
    return other[0]
